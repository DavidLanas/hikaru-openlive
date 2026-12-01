// crates/hikaru_dsp/src/effects/open_dynamics.rs
//
// Hikaru OpenDynamics — Procesador dinámico dual-banda (Low + High) con
// Sidechain externo (Pre/Post por pista) y cadena anidada `Sc FX` inspirada
// en Bitwig Studio Dynamics.

use crate::effects::WetFxChainHost;
use crate::plugin_node::DspPluginNode;
use hikaru_core::AudioBuffer;
use hikaru_plugin_host::{PluginInstance, PluginParamInfo};
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::Arc;

pub const DYN_PARAM_LO_RATIO: u32 = 0;
pub const DYN_PARAM_LO_KNEE: u32 = 1;
pub const DYN_PARAM_LO_THRESH: u32 = 2;
pub const DYN_PARAM_HI_RATIO: u32 = 3;
pub const DYN_PARAM_HI_KNEE: u32 = 4;
pub const DYN_PARAM_HI_THRESH: u32 = 5;
pub const DYN_PARAM_DETECTOR_MODE: u32 = 6;
pub const DYN_PARAM_ATTACK_MS: u32 = 7;
pub const DYN_PARAM_RELEASE_MS: u32 = 8;
pub const DYN_PARAM_OUTPUT_DB: u32 = 9;
pub const DYN_PARAM_SC_GAIN_DB: u32 = 10;
pub const DYN_PARAM_SC_SOURCE: u32 = 11;
pub const DYN_PARAM_COUNT: usize = 12;

pub const DYN_MIN_THRESH_DB: f32 = -60.0;
pub const DYN_MAX_THRESH_DB: f32 = 0.0;
pub const DYN_MAX_KNEE_DB: f32 = 24.0;
pub const DYN_MIN_ATTACK_MS: f32 = 0.1;
pub const DYN_MAX_ATTACK_MS: f32 = 500.0;
pub const DYN_MIN_RELEASE_MS: f32 = 1.0;
pub const DYN_MAX_RELEASE_MS: f32 = 2000.0;
pub const DYN_MIN_GAIN_DB: f32 = -24.0;
pub const DYN_MAX_GAIN_DB: f32 = 24.0;

pub const DYN_DISPLAY_HISTORY: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DetectorMode {
    #[default]
    Peak = 0,
    Rms = 1,
}

impl DetectorMode {
    pub fn from_norm(v: f32) -> Self {
        if v >= 0.5 {
            Self::Rms
        } else {
            Self::Peak
        }
    }

    pub fn to_norm(self) -> f32 {
        match self {
            Self::Peak => 0.0,
            Self::Rms => 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SidechainSource {
    #[default]
    DeviceInput,
    Track {
        track_idx: usize,
        post_fx: bool,
    },
}

impl SidechainSource {
    /// Codifica la fuente en un entero `0..=32` para parámetro normalizado.
    pub fn to_u32(self) -> u32 {
        match self {
            Self::DeviceInput => 0,
            Self::Track { track_idx, post_fx } => {
                1 + (track_idx.min(15) as u32) * 2 + u32::from(post_fx)
            }
        }
    }

    pub fn from_u32(v: u32) -> Self {
        if v == 0 {
            Self::DeviceInput
        } else {
            let idx = (v - 1).min(31);
            Self::Track {
                track_idx: (idx / 2) as usize,
                post_fx: (idx % 2) == 1,
            }
        }
    }

    pub fn to_norm(self) -> f32 {
        self.to_u32() as f32 / 32.0
    }

    pub fn from_norm(v: f32) -> Self {
        let idx = (v.clamp(0.0, 1.0) * 32.0).round() as u32;
        Self::from_u32(idx)
    }
}

/// Convierte un parámetro normalizado `[0..1]` (`0.5` = `1:1`) a ratio lineal.
/// - `norm > 0.5`: `1:1` .. `100:1`
/// - `norm < 0.5`: `0.01:1` .. `1:1`
pub fn norm_to_ratio(norm: f32) -> f32 {
    let n = norm.clamp(0.0, 1.0);
    if n >= 0.5 {
        let t = (n - 0.5) * 2.0;
        (1.0 / (1.0 - t).max(0.01)).clamp(1.0, 100.0)
    } else {
        let t = (0.5 - n) * 2.0;
        (1.0 - t).clamp(0.01, 1.0)
    }
}

/// Inversa de `norm_to_ratio`.
pub fn ratio_to_norm(ratio: f32) -> f32 {
    if ratio >= 1.0 {
        let t = 1.0 - 1.0 / ratio.clamp(1.0, 100.0);
        (0.5 + 0.5 * t).clamp(0.5, 1.0)
    } else {
        let t = 1.0 - ratio.clamp(0.01, 1.0);
        (0.5 - 0.5 * t).clamp(0.0, 0.5)
    }
}

pub fn format_ratio_label(ratio: f32) -> String {
    if ratio >= 99.0 {
        "∞:1".to_string()
    } else if ratio >= 1.0 {
        format!("{:.2}:1", ratio)
    } else {
        let inv = (1.0 / ratio.max(0.01)).min(100.0);
        if inv >= 99.0 {
            "1:∞".to_string()
        } else {
            format!("1:{:.2}", inv)
        }
    }
}

fn log_norm_to_ms(norm: f32, min_ms: f32, max_ms: f32) -> f32 {
    let n = norm.clamp(0.0, 1.0);
    min_ms * (max_ms / min_ms).powf(n)
}

fn ms_to_log_norm(ms: f32, min_ms: f32, max_ms: f32) -> f32 {
    let clamped = ms.clamp(min_ms, max_ms);
    ((clamped / min_ms).ln() / (max_ms / min_ms).ln()).clamp(0.0, 1.0)
}

#[inline]
fn db_to_lin(db: f32) -> f32 {
    10.0_f32.powf(db * 0.05)
}

#[inline]
fn lin_to_db(lin: f32) -> f32 {
    20.0 * lin.max(1e-6).log10()
}

/// Snapshot lock-free de telemetría para el panel visual de `Hikaru OpenDynamics`.
#[derive(Debug, Clone)]
pub struct OpenDynamicsTelemetrySnapshot {
    pub sc_level_db: f32,
    pub out_level_db: f32,
    pub gain_reduction_db: f32,
    pub env_in_db: f32,
    pub gr_history_db: [f32; DYN_DISPLAY_HISTORY],
    pub history_head: usize,
}

impl Default for OpenDynamicsTelemetrySnapshot {
    fn default() -> Self {
        Self {
            sc_level_db: -60.0,
            out_level_db: -60.0,
            gain_reduction_db: 0.0,
            env_in_db: -60.0,
            gr_history_db: [0.0; DYN_DISPLAY_HISTORY],
            history_head: 0,
        }
    }
}

/// Telemetría lock-free compartida entre audio thread y GUI.
pub struct OpenDynamicsTelemetry {
    sc_level_db_bits: AtomicU32,
    out_level_db_bits: AtomicU32,
    gain_reduction_db_bits: AtomicU32,
    env_in_db_bits: AtomicU32,
    gr_history_bits: [AtomicU32; DYN_DISPLAY_HISTORY],
    history_head: AtomicUsize,
}

impl OpenDynamicsTelemetry {
    pub fn new() -> Self {
        Self {
            sc_level_db_bits: AtomicU32::new((-60.0_f32).to_bits()),
            out_level_db_bits: AtomicU32::new((-60.0_f32).to_bits()),
            gain_reduction_db_bits: AtomicU32::new(0.0_f32.to_bits()),
            env_in_db_bits: AtomicU32::new((-60.0_f32).to_bits()),
            gr_history_bits: std::array::from_fn(|_| AtomicU32::new(0.0_f32.to_bits())),
            history_head: AtomicUsize::new(0),
        }
    }

    #[inline]
    pub fn publish_block(
        &self,
        sc_level_db: f32,
        out_level_db: f32,
        gain_reduction_db: f32,
        env_in_db: f32,
    ) {
        self.sc_level_db_bits
            .store(sc_level_db.to_bits(), Ordering::Relaxed);
        self.out_level_db_bits
            .store(out_level_db.to_bits(), Ordering::Relaxed);
        self.gain_reduction_db_bits
            .store(gain_reduction_db.to_bits(), Ordering::Relaxed);
        self.env_in_db_bits
            .store(env_in_db.to_bits(), Ordering::Relaxed);

        let idx = self.history_head.fetch_add(1, Ordering::Relaxed) % DYN_DISPLAY_HISTORY;
        self.gr_history_bits[idx].store(gain_reduction_db.to_bits(), Ordering::Relaxed);
    }

    pub fn snapshot(&self) -> OpenDynamicsTelemetrySnapshot {
        let mut gr_history_db = [0.0_f32; DYN_DISPLAY_HISTORY];
        for (dst, src) in gr_history_db.iter_mut().zip(self.gr_history_bits.iter()) {
            *dst = f32::from_bits(src.load(Ordering::Relaxed));
        }
        OpenDynamicsTelemetrySnapshot {
            sc_level_db: f32::from_bits(self.sc_level_db_bits.load(Ordering::Relaxed)),
            out_level_db: f32::from_bits(self.out_level_db_bits.load(Ordering::Relaxed)),
            gain_reduction_db: f32::from_bits(self.gain_reduction_db_bits.load(Ordering::Relaxed)),
            env_in_db: f32::from_bits(self.env_in_db_bits.load(Ordering::Relaxed)),
            gr_history_db,
            history_head: self.history_head.load(Ordering::Relaxed),
        }
    }
}

impl Default for OpenDynamicsTelemetry {
    fn default() -> Self {
        Self::new()
    }
}

/// Registro global `(engine_track_idx, slot_idx) -> Arc<OpenDynamicsTelemetry>`.
pub mod telemetry_reg {
    use super::OpenDynamicsTelemetry;
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex, OnceLock};

    type Key = (usize, usize);

    fn registry() -> &'static Mutex<HashMap<Key, Arc<OpenDynamicsTelemetry>>> {
        static REG: OnceLock<Mutex<HashMap<Key, Arc<OpenDynamicsTelemetry>>>> = OnceLock::new();
        REG.get_or_init(|| Mutex::new(HashMap::new()))
    }

    pub fn register(key: Key, handle: Arc<OpenDynamicsTelemetry>) {
        if let Ok(mut guard) = registry().lock() {
            guard.insert(key, handle);
        }
    }

    pub fn unregister(key: Key) {
        if let Ok(mut guard) = registry().lock() {
            guard.remove(&key);
        }
    }

    pub fn lookup(key: Key) -> Option<Arc<OpenDynamicsTelemetry>> {
        registry().lock().ok().and_then(|g| g.get(&key).cloned())
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OpenDynamicsParams {
    pub lo_ratio: f32,
    pub lo_knee_db: f32,
    pub lo_thresh_db: f32,
    pub hi_ratio: f32,
    pub hi_knee_db: f32,
    pub hi_thresh_db: f32,
    pub detector_mode: DetectorMode,
    pub attack_ms: f32,
    pub release_ms: f32,
    pub output_db: f32,
    pub sc_gain_db: f32,
    pub sc_source: SidechainSource,
}

impl Default for OpenDynamicsParams {
    fn default() -> Self {
        Self {
            lo_ratio: 1.0,
            lo_knee_db: 6.0,
            lo_thresh_db: -30.0,
            hi_ratio: 1.0,
            hi_knee_db: 6.0,
            hi_thresh_db: -10.0,
            detector_mode: DetectorMode::Peak,
            attack_ms: 10.0,
            release_ms: 100.0,
            output_db: 0.0,
            sc_gain_db: 0.0,
            sc_source: SidechainSource::DeviceInput,
        }
    }
}

impl OpenDynamicsParams {
    /// Evalúa la ganancia de transferencia (delta en dB respecto a `in_db`, sin Output makeup).
    pub fn eval_gain_db(&self, in_db: f32) -> f32 {
        // Banda High (por encima de hi_thresh_db)
        let slope_hi = (1.0 / self.hi_ratio.max(0.01)) - 1.0;
        let k_hi = self.hi_knee_db.max(0.0);
        let delta_hi = if k_hi < 1e-4 {
            if in_db > self.hi_thresh_db {
                slope_hi * (in_db - self.hi_thresh_db)
            } else {
                0.0
            }
        } else if in_db >= self.hi_thresh_db + k_hi * 0.5 {
            slope_hi * (in_db - self.hi_thresh_db)
        } else if in_db > self.hi_thresh_db - k_hi * 0.5 {
            let x = in_db - self.hi_thresh_db + k_hi * 0.5;
            slope_hi * (x * x) / (2.0 * k_hi)
        } else {
            0.0
        };

        // Banda Low (por debajo de lo_thresh_db)
        let slope_lo = self.lo_ratio - 1.0;
        let k_lo = self.lo_knee_db.max(0.0);
        let d_lo = self.lo_thresh_db - in_db;
        let delta_lo = if k_lo < 1e-4 {
            if d_lo > 0.0 {
                -slope_lo * d_lo
            } else {
                0.0
            }
        } else if d_lo >= k_lo * 0.5 {
            -slope_lo * d_lo
        } else if d_lo > -k_lo * 0.5 {
            let x = d_lo + k_lo * 0.5;
            -slope_lo * (x * x) / (2.0 * k_lo)
        } else {
            0.0
        };

        (delta_hi + delta_lo).clamp(-60.0, 36.0)
    }

    pub fn eval_transfer_db(&self, in_db: f32) -> f32 {
        in_db + self.eval_gain_db(in_db)
    }

    pub fn get_normalized(&self, id: u32) -> Option<f32> {
        let v = match id {
            DYN_PARAM_LO_RATIO => ratio_to_norm(self.lo_ratio),
            DYN_PARAM_LO_KNEE => (self.lo_knee_db / DYN_MAX_KNEE_DB).clamp(0.0, 1.0),
            DYN_PARAM_LO_THRESH => {
                ((self.lo_thresh_db - DYN_MIN_THRESH_DB) / (DYN_MAX_THRESH_DB - DYN_MIN_THRESH_DB))
                    .clamp(0.0, 1.0)
            }
            DYN_PARAM_HI_RATIO => ratio_to_norm(self.hi_ratio),
            DYN_PARAM_HI_KNEE => (self.hi_knee_db / DYN_MAX_KNEE_DB).clamp(0.0, 1.0),
            DYN_PARAM_HI_THRESH => {
                ((self.hi_thresh_db - DYN_MIN_THRESH_DB) / (DYN_MAX_THRESH_DB - DYN_MIN_THRESH_DB))
                    .clamp(0.0, 1.0)
            }
            DYN_PARAM_DETECTOR_MODE => self.detector_mode.to_norm(),
            DYN_PARAM_ATTACK_MS => {
                ms_to_log_norm(self.attack_ms, DYN_MIN_ATTACK_MS, DYN_MAX_ATTACK_MS)
            }
            DYN_PARAM_RELEASE_MS => {
                ms_to_log_norm(self.release_ms, DYN_MIN_RELEASE_MS, DYN_MAX_RELEASE_MS)
            }
            DYN_PARAM_OUTPUT_DB => {
                ((self.output_db - DYN_MIN_GAIN_DB) / (DYN_MAX_GAIN_DB - DYN_MIN_GAIN_DB))
                    .clamp(0.0, 1.0)
            }
            DYN_PARAM_SC_GAIN_DB => {
                ((self.sc_gain_db - DYN_MIN_GAIN_DB) / (DYN_MAX_GAIN_DB - DYN_MIN_GAIN_DB))
                    .clamp(0.0, 1.0)
            }
            DYN_PARAM_SC_SOURCE => self.sc_source.to_norm(),
            _ => return None,
        };
        Some(v)
    }

    pub fn set_normalized(&mut self, id: u32, val: f32) -> bool {
        let v = val.clamp(0.0, 1.0);
        match id {
            DYN_PARAM_LO_RATIO => self.lo_ratio = norm_to_ratio(v),
            DYN_PARAM_LO_KNEE => self.lo_knee_db = v * DYN_MAX_KNEE_DB,
            DYN_PARAM_LO_THRESH => {
                self.lo_thresh_db =
                    DYN_MIN_THRESH_DB + v * (DYN_MAX_THRESH_DB - DYN_MIN_THRESH_DB);
            }
            DYN_PARAM_HI_RATIO => self.hi_ratio = norm_to_ratio(v),
            DYN_PARAM_HI_KNEE => self.hi_knee_db = v * DYN_MAX_KNEE_DB,
            DYN_PARAM_HI_THRESH => {
                self.hi_thresh_db =
                    DYN_MIN_THRESH_DB + v * (DYN_MAX_THRESH_DB - DYN_MIN_THRESH_DB);
            }
            DYN_PARAM_DETECTOR_MODE => self.detector_mode = DetectorMode::from_norm(v),
            DYN_PARAM_ATTACK_MS => {
                self.attack_ms = log_norm_to_ms(v, DYN_MIN_ATTACK_MS, DYN_MAX_ATTACK_MS);
            }
            DYN_PARAM_RELEASE_MS => {
                self.release_ms = log_norm_to_ms(v, DYN_MIN_RELEASE_MS, DYN_MAX_RELEASE_MS);
            }
            DYN_PARAM_OUTPUT_DB => {
                self.output_db = DYN_MIN_GAIN_DB + v * (DYN_MAX_GAIN_DB - DYN_MIN_GAIN_DB);
            }
            DYN_PARAM_SC_GAIN_DB => {
                self.sc_gain_db = DYN_MIN_GAIN_DB + v * (DYN_MAX_GAIN_DB - DYN_MIN_GAIN_DB);
            }
            DYN_PARAM_SC_SOURCE => self.sc_source = SidechainSource::from_norm(v),
            _ => return false,
        }
        true
    }
}

pub struct OpenDynamicsEffect {
    sample_rate: f32,
    params: OpenDynamicsParams,
    env_db: f32,
    rms_sq: f32,
    sc_scratch: Vec<f32>,
    sc_chain: Vec<DspPluginNode>,
    telemetry: Arc<OpenDynamicsTelemetry>,
}

impl OpenDynamicsEffect {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate: sample_rate.max(8_000.0),
            params: OpenDynamicsParams::default(),
            env_db: -60.0,
            rms_sq: 0.0,
            sc_scratch: vec![0.0; 4096],
            sc_chain: Vec::new(),
            telemetry: Arc::new(OpenDynamicsTelemetry::new()),
        }
    }

    pub fn telemetry(&self) -> Arc<OpenDynamicsTelemetry> {
        Arc::clone(&self.telemetry)
    }

    pub fn params(&self) -> OpenDynamicsParams {
        self.params
    }

    pub fn set_params(&mut self, params: OpenDynamicsParams) {
        self.params = params;
    }

    pub fn sidechain_source(&self) -> SidechainSource {
        self.params.sc_source
    }

    pub fn set_sidechain_source(&mut self, source: SidechainSource) {
        self.params.sc_source = source;
    }

    /// Procesa `buffer` usando opcionalmente un buffer externo `sidechain_buf`
    /// (interleaved stereo) como señal de detección.
    pub fn process_with_sidechain(
        &mut self,
        buffer: &mut AudioBuffer,
        sidechain_buf: Option<&[f32]>,
    ) {
        let n = buffer.samples.len();
        if n < 2 {
            return;
        }
        let frames = n / 2;
        if self.sc_scratch.len() < n {
            self.sc_scratch.resize(n, 0.0);
        }

        // 1. Copiar señal sidechain (o Device Input) al scratch.
        match sidechain_buf {
            Some(sc) if sc.len() >= n => {
                self.sc_scratch[..n].copy_from_slice(&sc[..n]);
            }
            _ => {
                self.sc_scratch[..n].copy_from_slice(&buffer.samples[..n]);
            }
        }

        // 2. Pasar la señal sidechain por la cadena anidada `Sc FX` si existe.
        if !self.sc_chain.is_empty() {
            let mut sc_audio = AudioBuffer::new(&mut self.sc_scratch[..n]);
            for node in &mut self.sc_chain {
                if node.is_active {
                    node.process(&mut sc_audio, &[]);
                }
            }
        }

        // 3. Coeficientes de detector y envolvente.
        let sr = self.sample_rate.max(8_000.0);
        let rms_alpha = 1.0 - (-1.0 / (0.010 * sr)).exp();
        let att_coeff = (-1.0 / ((self.params.attack_ms.max(0.05) * 0.001) * sr)).exp();
        let rel_coeff = (-1.0 / ((self.params.release_ms.max(0.5) * 0.001) * sr)).exp();
        let sc_gain_lin = db_to_lin(self.params.sc_gain_db);
        let out_gain_db = self.params.output_db;
        let is_rms = self.params.detector_mode == DetectorMode::Rms;

        let mut sc_peak_lin = 0.0_f32;
        let mut out_peak_lin = 0.0_f32;
        let mut last_gr_db = 0.0_f32;

        for f in 0..frames {
            let i = f * 2;
            let sc_l = self.sc_scratch[i] * sc_gain_lin;
            let sc_r = self.sc_scratch[i + 1] * sc_gain_lin;

            let det_lin = if is_rms {
                let sq = 0.5 * (sc_l * sc_l + sc_r * sc_r);
                self.rms_sq += rms_alpha * (sq - self.rms_sq);
                self.rms_sq.max(0.0).sqrt()
            } else {
                sc_l.abs().max(sc_r.abs())
            };

            if det_lin > sc_peak_lin {
                sc_peak_lin = det_lin;
            }

            let inst_db = lin_to_db(det_lin).clamp(-96.0, 24.0);
            if inst_db > self.env_db {
                self.env_db = att_coeff * self.env_db + (1.0 - att_coeff) * inst_db;
            } else {
                self.env_db = rel_coeff * self.env_db + (1.0 - rel_coeff) * inst_db;
            }

            let gain_db = self.params.eval_gain_db(self.env_db);
            last_gr_db = gain_db;
            let total_gain = db_to_lin(gain_db + out_gain_db);

            let out_l = buffer.samples[i] * total_gain;
            let out_r = buffer.samples[i + 1] * total_gain;
            buffer.samples[i] = out_l;
            buffer.samples[i + 1] = out_r;

            let out_abs = out_l.abs().max(out_r.abs());
            if out_abs > out_peak_lin {
                out_peak_lin = out_abs;
            }
        }

        let sc_db = lin_to_db(sc_peak_lin).clamp(-60.0, 6.0);
        let out_db = lin_to_db(out_peak_lin).clamp(-60.0, 6.0);
        self.telemetry.publish_block(
            sc_db,
            out_db,
            last_gr_db,
            self.env_db.clamp(-60.0, 6.0),
        );
    }
}

impl WetFxChainHost for OpenDynamicsEffect {
    fn wet_chain(&self) -> &[DspPluginNode] {
        &self.sc_chain
    }

    fn wet_chain_mut(&mut self) -> &mut Vec<DspPluginNode> {
        &mut self.sc_chain
    }

    fn insert_wet_fx(&mut self, mut node: DspPluginNode) {
        node.instance.set_sample_rate(self.sample_rate);
        self.sc_chain.push(node);
    }

    fn remove_wet_fx(&mut self, wet_idx: usize) {
        if wet_idx < self.sc_chain.len() {
            self.sc_chain.remove(wet_idx);
        }
    }

    fn set_wet_fx_active(&mut self, wet_idx: usize, active: bool) {
        if let Some(node) = self.sc_chain.get_mut(wet_idx) {
            node.is_active = active;
        }
    }

    fn set_wet_fx_param(&mut self, wet_idx: usize, param_id: u32, value: f32) {
        if let Some(node) = self.sc_chain.get_mut(wet_idx) {
            node.set_param_normalized(param_id, value);
        }
    }

    fn sync_wet_fx_params(&mut self, wet_idx: usize, params: &[(u32, f32)]) {
        if let Some(node) = self.sc_chain.get_mut(wet_idx) {
            node.sync_params(params);
        }
    }
}

impl PluginInstance for OpenDynamicsEffect {
    fn process(&mut self, buffer: &mut AudioBuffer) {
        self.process_with_sidechain(buffer, None);
    }

    fn set_sample_rate(&mut self, sample_rate: f32) {
        self.sample_rate = sample_rate.max(8_000.0);
        for node in &mut self.sc_chain {
            node.instance.set_sample_rate(self.sample_rate);
        }
    }

    fn latency_samples(&self) -> u32 {
        0
    }

    fn set_transport(&mut self, transport: hikaru_plugin_host::HostTransportInfo) {
        for node in &mut self.sc_chain {
            node.set_transport(transport);
        }
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
        Some(self)
    }

    fn show_gui_embedded(&mut self, _: hikaru_plugin_host::RawWindowHandle) -> Result<(), String> {
        Err("Native plugin".to_string())
    }

    fn show_gui_floating(&mut self) -> Result<(), String> {
        Err("Native plugin".to_string())
    }

    fn hide_gui(&mut self) {}

    fn get_name(&self) -> &str {
        "Hikaru OpenDynamics"
    }

    fn param_count(&mut self) -> usize {
        DYN_PARAM_COUNT
    }

    fn param_info(&mut self, index: usize) -> Option<PluginParamInfo> {
        let def = OpenDynamicsParams::default();
        let mk = |id: u32, name: &str, unit: &str, min: f32, max: f32, step_count: i32| {
            PluginParamInfo {
                id,
                name: name.to_string(),
                unit: unit.to_string(),
                default_value: def.get_normalized(id).unwrap_or(0.0),
                min,
                max,
                step_count,
                can_automate: true,
                is_modulatable: true,
            }
        };
        match index as u32 {
            DYN_PARAM_LO_RATIO => Some(mk(0, "Low Ratio", "", 0.0, 1.0, 0)),
            DYN_PARAM_LO_KNEE => Some(mk(1, "Low Knee", "dB", 0.0, DYN_MAX_KNEE_DB, 0)),
            DYN_PARAM_LO_THRESH => {
                Some(mk(2, "Low Threshold", "dB", DYN_MIN_THRESH_DB, DYN_MAX_THRESH_DB, 0))
            }
            DYN_PARAM_HI_RATIO => Some(mk(3, "High Ratio", "", 0.0, 1.0, 0)),
            DYN_PARAM_HI_KNEE => Some(mk(4, "High Knee", "dB", 0.0, DYN_MAX_KNEE_DB, 0)),
            DYN_PARAM_HI_THRESH => {
                Some(mk(5, "High Threshold", "dB", DYN_MIN_THRESH_DB, DYN_MAX_THRESH_DB, 0))
            }
            DYN_PARAM_DETECTOR_MODE => Some(mk(6, "Detector Mode", "", 0.0, 1.0, 1)),
            DYN_PARAM_ATTACK_MS => {
                Some(mk(7, "Attack", "ms", DYN_MIN_ATTACK_MS, DYN_MAX_ATTACK_MS, 0))
            }
            DYN_PARAM_RELEASE_MS => {
                Some(mk(8, "Release", "ms", DYN_MIN_RELEASE_MS, DYN_MAX_RELEASE_MS, 0))
            }
            DYN_PARAM_OUTPUT_DB => Some(mk(9, "Output Gain", "dB", DYN_MIN_GAIN_DB, DYN_MAX_GAIN_DB, 0)),
            DYN_PARAM_SC_GAIN_DB => {
                Some(mk(10, "Sidechain Gain", "dB", DYN_MIN_GAIN_DB, DYN_MAX_GAIN_DB, 0))
            }
            DYN_PARAM_SC_SOURCE => Some(mk(11, "Sidechain Source", "", 0.0, 32.0, 32)),
            _ => None,
        }
    }

    fn get_param_normalized(&mut self, id: u32) -> Option<f32> {
        self.params.get_normalized(id)
    }

    fn set_param_normalized(&mut self, id: u32, value: f32) -> bool {
        self.params.set_normalized(id, value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn param_roundtrip_and_ratios() {
        let mut p = OpenDynamicsParams::default();
        assert!((p.lo_ratio - 1.0).abs() < 1e-5);
        assert!((p.hi_ratio - 1.0).abs() < 1e-5);
        for id in 0..DYN_PARAM_COUNT as u32 {
            let norm = p.get_normalized(id).expect("valid param id");
            assert!(p.set_normalized(id, norm));
        }
        assert!((norm_to_ratio(0.5) - 1.0).abs() < 1e-5);
        assert!((norm_to_ratio(0.875) - 4.0).abs() < 1e-3);
        assert!((ratio_to_norm(4.0) - 0.875).abs() < 1e-4);
    }

    #[test]
    fn high_compression_attenuates_above_threshold() {
        let mut fx = OpenDynamicsEffect::new(48_000.0);
        let mut p = OpenDynamicsParams::default();
        p.hi_thresh_db = -20.0;
        p.hi_ratio = 4.0;
        p.hi_knee_db = 0.0;
        p.attack_ms = 0.5;
        p.release_ms = 50.0;
        fx.set_params(p);

        // Señal constante a 0 dBFS (amplitud 1.0)
        let mut samples = vec![1.0_f32; 4096];
        let mut buf = AudioBuffer::new(&mut samples);
        fx.process(&mut buf);

        let tail_l = buf.samples[4094].abs();
        let tail_db = lin_to_db(tail_l);
        // Con threshold -20 dB y ratio 4:1, 0 dB -> -15 dB
        assert!(
            (tail_db - (-15.0)).abs() < 0.8,
            "expected ~ -15 dB, got {tail_db}"
        );
    }

    #[test]
    fn external_sidechain_ducks_main_signal() {
        let mut fx = OpenDynamicsEffect::new(48_000.0);
        let mut p = OpenDynamicsParams::default();
        p.hi_thresh_db = -24.0;
        p.hi_ratio = 10.0;
        p.hi_knee_db = 0.0;
        p.attack_ms = 0.2;
        p.release_ms = 80.0;
        fx.set_params(p);

        // Main signal bajito (-30 dB), no debería comprimirse por sí solo
        let main_amp = db_to_lin(-30.0);
        let mut main_samples = vec![main_amp; 2048];
        let mut buf = AudioBuffer::new(&mut main_samples);

        // Sidechain fuerte (0 dBFS, ej. bombo)
        let sc_samples = vec![1.0_f32; 2048];
        fx.process_with_sidechain(&mut buf, Some(&sc_samples));

        let ducked_db = lin_to_db(buf.samples[2046].abs());
        // Sidechain excede -24 dB por 24 dB con 10:1 => GR ~ -21.6 dB => main pasa de -30 dB a ~ -51.6 dB
        assert!(
            ducked_db < -48.0,
            "expected strong sidechain ducking below -48 dB, got {ducked_db}"
        );
    }

    #[test]
    fn low_expansion_attenuates_quiet_signals() {
        let mut fx = OpenDynamicsEffect::new(48_000.0);
        let mut p = OpenDynamicsParams::default();
        p.lo_thresh_db = -20.0;
        p.lo_ratio = 2.0;
        p.lo_knee_db = 0.0;
        p.attack_ms = 0.5;
        p.release_ms = 20.0;
        fx.set_params(p);

        let in_amp = db_to_lin(-30.0);
        let mut samples = vec![in_amp; 4096];
        let mut buf = AudioBuffer::new(&mut samples);
        fx.process(&mut buf);

        let out_db = lin_to_db(buf.samples[4094].abs());
        // -30 dB está 10 dB bajo -20 dB; con lo_ratio 2:1 => -40 dB
        assert!(
            (out_db - (-40.0)).abs() < 1.0,
            "expected ~ -40 dB, got {out_db}"
        );
    }
}
