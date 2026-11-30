// Hikaru OpenLive / OpenStudio - Mixer model + Channel Strip kit (egui)
// GNU AGPLv3
// crates/hikaru_gui/src/views/mixer.rs

use egui::{pos2, vec2, Align2, Color32, Rect, RichText, ScrollArea, Sense, Stroke, Ui};

use crate::app::{AppState, PanMode};
use crate::audio_proxy::GuiCommand;
use crate::theme::*;
use crate::views::arranger_view::{self, StripTarget};
use crate::views::hikaru_native_plugins::hikaru_opendms::OpenDms;
use crate::views::hikaru_native_plugins::hikaru_opengrid::HikaruOpenGrid;
use crate::views::hikaru_native_plugins::hikaru_openpoly::HikaruOpenPoly;
use crate::views::hikaru_native_plugins::hikaru_openwavetable::WavetableEditor;

pub const BOTTOM_MIXER_TRACK_WIDTH: f32 = 85.0;
pub const BOTTOM_MIXER_SIDEBAR_WIDTH: f32 = 64.0;
pub const BOTTOM_MIXER_PINNED_WIDTH: f32 = 172.0;
pub const BOTTOM_MIXER_MIN_HEIGHT: f32 = 180.0;

#[derive(Clone, Debug)]
pub struct MixerDeviceDrag {
    pub source_target: StripTarget,
    pub source_slot: usize,
    pub device_name: String,
}

#[derive(Clone, Debug)]
pub struct MixerDeviceChipData {
    pub slot: usize,
    pub name: String,
    pub active: bool,
    pub has_gui: bool,
}

pub const EMPTY_SLOT_NAME: &str = "Empty Slot";

#[derive(Clone, Debug)]
pub struct ExternalParamState {
    pub info: hikaru_plugin_host::PluginParamInfo,
    pub value: f32,
    pub pending_to_engine: bool,
    /// Texto exacto formateado por el plugin (ej. `"50.0000000"`, `"440 Hz"`).
    /// Si es `None` o si el valor cambió localmente sin re-formateo, cae a
    /// `info.display_value(value)`.
    pub display_text: Option<String>,
    /// Último valor efectivo (`base + mod`) enviado al motor (para evitar spam
    /// por frame cuando el modulador no cambió).
    pub last_sent_effective: Option<f32>,
    /// Último delta de modulación CLAP enviado al motor.
    pub last_sent_mod: f32,
}

impl ExternalParamState {
    pub fn display(&self) -> String {
        if let Some(ref text) = self.display_text {
            if !text.trim().is_empty() {
                return text.clone();
            }
        }
        self.info.display_value(self.value)
    }

    /// Valor formateado para mostrar un valor arbitrario (ej. valor modulado en vivo).
    pub fn format_value(&self, norm: f32) -> String {
        if (norm - self.value).abs() <= 1e-5 {
            if let Some(ref text) = self.display_text {
                if !text.trim().is_empty() {
                    return text.clone();
                }
            }
        }
        self.info.display_value(norm)
    }
}

#[derive(Clone, Debug, Default)]
pub enum ExternalParamsStatus {
    #[default]
    Idle,
    Probing,
    Ready,
    Error(String),
    Failed(String),
}

#[derive(Clone, Debug)]
pub struct DspSlot {
    pub id: usize,
    pub name: String,
    pub active: bool,
    pub is_open: bool,
    pub wavetable: WavetableEditor,
    pub open_poly: Option<HikaruOpenPoly>,
    pub open_grid: Option<HikaruOpenGrid>,
    pub dms_state: Option<OpenDms>,
    pub sampler_state: Option<crate::views::hikaru_native_plugins::HikaruSampler>,
    pub menu_open: bool,
    pub options_open: bool,
    pub external: Option<hikaru_plugin_host::PluginDescriptor>,
    pub load_error: Option<String>,
    pub cached_params: Vec<ExternalParamState>,
    pending_external_params: Vec<(u32, f32)>,
    pub params_status: ExternalParamsStatus,
    pub has_gui: Option<bool>,
    /// Estado del Device Modulator Bay acoplado a este dispositivo (Bitwig `SHOW MODULATORS`).
    pub modulators_open: bool,
    /// Panel Device Remote Controls (2×4 slots, Bitwig `SHOW REMOTE CONTROLS`).
    pub remotes: crate::views::remote_controls::RemoteControlsState,
    /// Filtro de búsqueda en vivo de los parámetros públicos del plugin externo.
    pub param_search: String,
    /// Si la lista de parámetros públicos del plugin externo está expandida.
    pub params_expanded: bool,
    /// Nombre del preset actual del dispositivo (por defecto `"init"`, estilo Bitwig).
    pub preset_name: String,
    /// Si este slot ya envió `LoadExternalPlugin` al motor de audio.
    pub engine_loaded: bool,
    /// Estado binario guardado del plugin externo (VST3 `getState` / CLAP `state.save`),
    /// persistido al cerrar/reabrir la ventana nativa para mantener presets y ajustes.
    pub saved_state: Option<Vec<u8>>,
    /// Parámetros modificados desde el rack mientras la ventana nativa estaba cerrada;
    /// se aplican encima de `saved_state` al reabrir para no perder cambios del rack.
    pub rack_overrides_since_state: Vec<(u32, f32)>,
    /// Cadena de dispositivos anidados `Wet FX` (estilo Bitwig Studio, ej. en `Hikaru Open8-Bit`).
    pub wet_fx_chain: Vec<DspSlot>,
}

impl Default for DspSlot {
    fn default() -> Self {
        Self::new(0, EMPTY_SLOT_NAME.to_string())
    }
}

impl DspSlot {
    pub fn is_open_poly_name(name: &str) -> bool {
        matches!(
            name,
            "OpenPoly" | "Hikaru OpenPoly" | "OpenWavetable" | "Hikaru OpenWavetable"
        )
    }

    pub fn is_open_grid_name(name: &str) -> bool {
        matches!(name, "OpenGrid" | "Hikaru OpenGrid" | "Poly Grid")
    }

    pub fn new(id: usize, name: String) -> Self {
        let open_poly = if Self::is_open_poly_name(&name) {
            Some(HikaruOpenPoly::default())
        } else {
            None
        };
        let open_grid = if Self::is_open_grid_name(&name) {
            Some(HikaruOpenGrid::default())
        } else {
            None
        };
        Self {
            id,
            name,
            active: true,
            is_open: false,
            wavetable: WavetableEditor::new(),
            open_poly,
            open_grid,
            dms_state: None,
            sampler_state: None,
            menu_open: false,
            options_open: false,
            external: None,
            load_error: None,
            cached_params: Vec::new(),
            pending_external_params: Vec::new(),
            params_status: ExternalParamsStatus::Idle,
            has_gui: None,
            modulators_open: false,
            remotes: crate::views::remote_controls::RemoteControlsState::default(),
            param_search: String::new(),
            params_expanded: true,
            preset_name: "init".to_string(),
            engine_loaded: false,
            saved_state: None,
            rack_overrides_since_state: Vec::new(),
            wet_fx_chain: Vec::new(),
        }
    }

    pub fn is_open_poly(&self) -> bool {
        Self::is_open_poly_name(&self.name)
    }

    pub fn open_poly_mut(&mut self) -> &mut HikaruOpenPoly {
        self.open_poly.get_or_insert_with(HikaruOpenPoly::default)
    }

    pub fn is_open_grid(&self) -> bool {
        Self::is_open_grid_name(&self.name)
    }

    pub fn open_grid_mut(&mut self) -> &mut HikaruOpenGrid {
        self.open_grid.get_or_insert_with(HikaruOpenGrid::default)
    }

    pub fn has_editor(&self) -> bool {
        if self.external.is_some() {
            return self
                .has_gui
                .unwrap_or_else(|| self.external.as_ref().is_some_and(|p| p.has_gui));
        }
        matches!(
            self.name.as_str(),
            "OpenPoly"
                | "Hikaru OpenPoly"
                | "OpenGrid"
                | "Hikaru OpenGrid"
                | "Poly Grid"
                | "OpenWavetable"
                | "Hikaru OpenDMS"
                | "Sampler"
                | "Hikaru Sampler"
        )
    }

    pub fn is_empty_slot(&self) -> bool {
        self.external.is_none() && self.name == EMPTY_SLOT_NAME
    }

    pub fn take_pending_external_params(&mut self) -> Vec<(u32, f32)> {
        std::mem::take(&mut self.pending_external_params)
    }

    pub fn enqueue_external_param(&mut self, id: u32, value: f32) {
        if let Some(entry) = self
            .pending_external_params
            .iter_mut()
            .find(|(existing, _)| *existing == id)
        {
            entry.1 = value;
        } else {
            self.pending_external_params.push((id, value));
        }
    }

    pub fn set_external_param(&mut self, id: u32, value: f32) -> Option<f32> {
        let param = self.cached_params.iter_mut().find(|p| p.info.id == id)?;
        let snapped = param.info.snap(value);
        if (param.value - snapped).abs() <= f32::EPSILON {
            return None;
        }
        param.value = snapped;
        self.enqueue_external_param(id, snapped);
        Some(snapped)
    }
}

#[derive(Clone, Debug)]
pub struct SendConnection {
    pub target_id: usize,
    pub amount: f32,
}

#[derive(Clone, Debug)]
pub struct Track {
    pub id: usize,
    pub name: String,
    pub color: Color32,
    pub volume: f32,
    pub pan: f32,
    pub pan_mode: PanMode,
    pub mute: bool,
    pub solo: bool,
    pub arm: bool,
    pub is_master: bool,
    pub is_group: bool,
    pub parent_group_id: Option<usize>,
    pub is_expanded: bool,
    pub route_destination_id: usize,
    pub sends: Vec<SendConnection>,
    pub effects: Vec<DspSlot>,
    pub remotes: crate::views::remote_controls::RemoteControlsState,
    pub matrix_idx: Option<usize>,
    pub width: f32,
}

impl Track {
    pub fn new(id: usize, name: String, is_master: bool) -> Self {
        let palette = [
            Color32::from_rgb(0xFF, 0x55, 0x00), // Bitwig Orange (Track 1)
            Color32::from_rgb(0xE5, 0xAE, 0x19), // Bitwig Yellow (Track 2)
            Color32::from_rgb(0x3A, 0xA8, 0xE0), // Bitwig Sky Blue (Track 3)
            Color32::from_rgb(0x28, 0xD9, 0x59), // Bitwig Emerald (Track 4)
            Color32::from_rgb(0xB8, 0x6B, 0xF5), // Bitwig Violet (Track 5)
            Color32::from_rgb(0xF2, 0x44, 0x3D), // Bitwig Coral Red (Track 6)
            Color32::from_rgb(0x00, 0xC7, 0xE6), // Bitwig Cyan (Track 7)
            Color32::from_rgb(0xFF, 0x9E, 0x1B), // Bitwig Amber (Track 8)
        ];
        let color = if is_master {
            Color32::from_rgb(0x82, 0x84, 0x88)
        } else {
            palette[id.saturating_sub(1) % palette.len()]
        };
        Self {
            id,
            name,
            color,
            volume: 0.75,
            pan: 0.0,
            pan_mode: PanMode::Stereo,
            mute: false,
            solo: false,
            arm: false,
            is_master,
            is_group: false,
            parent_group_id: None,
            is_expanded: true,
            route_destination_id: 0,
            sends: Vec::new(),
            effects: Vec::new(),
            remotes: crate::views::remote_controls::RemoteControlsState::default(),
            matrix_idx: None,
            width: arranger_view::DEFAULT_TRACK_WIDTH,
        }
    }

    pub fn new_group(id: usize, name: String) -> Self {
        let mut tr = Self::new(id, name, false);
        tr.is_group = true;
        tr.color = Color32::from_rgb(0xE5, 0xAE, 0x19); // Bitwig Group Yellow
        tr
    }

    pub fn new_fx(id: usize, name: String) -> Self {
        let mut tr = Self::new(id, name, false);
        tr.color = Color32::from_rgb(0x9A, 0x9C, 0xA2); // Bitwig FX Track light grey
        tr
    }

    /// Returns the send level (`0.0..=1.0`) routed to `target_id` (e.g. `ROUTE_FX_BASE + fx_idx`).
    pub fn send_amount(&self, target_id: usize) -> f32 {
        self.sends
            .iter()
            .find(|s| s.target_id == target_id)
            .map(|s| s.amount.clamp(0.0, 1.0))
            .unwrap_or(0.0)
    }

    /// Sets the send level (`0.0..=1.0`) routed to `target_id`.
    /// Removes the connection when `amount <= 0.0`.
    pub fn set_send_amount(&mut self, target_id: usize, amount: f32) {
        let clamped = if amount.is_finite() {
            amount.clamp(0.0, 1.0)
        } else {
            0.0
        };
        if clamped <= f32::EPSILON {
            self.sends.retain(|s| s.target_id != target_id);
        } else if let Some(existing) = self.sends.iter_mut().find(|s| s.target_id == target_id) {
            existing.amount = clamped;
        } else {
            self.sends.push(SendConnection {
                target_id,
                amount: clamped,
            });
        }
    }
}

pub fn send_db_text(amount: f32) -> String {
    if !amount.is_finite() || amount <= 0.001 {
        "-inf dB".to_string()
    } else {
        db_text(amount)
    }
}

/// Returns `true` if the track at `idx` is visible (all ancestor groups are expanded).
pub fn is_track_visible(tracks: &[Track], idx: usize) -> bool {
    let mut cur = tracks.get(idx).and_then(|t| t.parent_group_id);
    let mut guard = 0;
    while let Some(gid) = cur {
        guard += 1;
        if guard > 32 {
            break;
        }
        if let Some(parent) = tracks.iter().find(|t| t.id == gid) {
            if !parent.is_expanded {
                return false;
            }
            cur = parent.parent_group_id;
        } else {
            break;
        }
    }
    true
}

/// Returns the nesting depth of `tracks[idx]` (0 for top-level tracks).
pub fn track_group_depth(tracks: &[Track], idx: usize) -> usize {
    let mut depth = 0;
    let mut cur = tracks.get(idx).and_then(|t| t.parent_group_id);
    while let Some(gid) = cur {
        depth += 1;
        if depth > 32 {
            break;
        }
        cur = tracks.iter().find(|t| t.id == gid).and_then(|p| p.parent_group_id);
    }
    depth
}

/// Returns indices of direct children of `group_id`.
pub fn group_children_indices(tracks: &[Track], group_id: usize) -> Vec<usize> {
    tracks
        .iter()
        .enumerate()
        .filter_map(|(i, t)| (t.parent_group_id == Some(group_id)).then_some(i))
        .collect()
}

pub fn duplicate_device_chain(slots: &[DspSlot]) -> Vec<DspSlot> {
    slots.to_vec()
}

pub fn db_text(volume: f32) -> String {
    let db_val = if volume <= 0.0 {
        -60.0
    } else if volume <= 0.75 {
        -60.0 + (volume / 0.75) * 60.0
    } else {
        ((volume - 0.75) / 0.25) * 6.0
    };
    format!("{:.1} dB", db_val)
}

pub fn level_db_text(level: f32) -> String {
    let db_val = if level <= 0.0 {
        -60.0
    } else {
        (20.0 * level.log10()).clamp(-60.0, 6.0)
    };
    format!("{:.1}dB", db_val)
}

pub fn peak_db_readout(level: f32) -> (String, bool) {
    let level = if level.is_finite() { level.max(0.0) } else { 0.0 };
    if level <= 0.001 {
        return ("-inf".to_string(), false);
    }
    let db = (20.0 * level.log10()).clamp(-60.0, 12.0);
    let clip = db > 0.0 || level > 0.9;
    let text = if db > 0.0 {
        format!("+{:.1}", db)
    } else {
        format!("{:.1}", db)
    };
    (text, clip)
}

pub const VU_CLIP_RED: u32 = 0xFF3B30;
pub const VU_PEAK_AMBER: u32 = 0xFF9E2C;
pub const VU_WIDTH: f32 = 14.0;
pub const VU_HEIGHT: f32 = 84.0;

pub fn smooth_peak(previous: f32, target: f32) -> f32 {
    let prev = if previous.is_finite() { previous } else { 0.0 };
    let tgt = if target.is_finite() {
        target.clamp(0.0, 1.0)
    } else {
        0.0
    };
    if tgt > prev {
        prev + (tgt - prev) * 0.6
    } else {
        prev + (tgt - prev) * 0.12
    }
}

pub fn vertical_vu_meter(ui: &mut Ui, level: f32, width: f32, height: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let painter = ui.painter_at(rect);

    let fw = rect.width();
    let fh = rect.height();
    let ox = rect.left();
    let oy = rect.top();

    painter.rect_filled(rect, 0.0, Color32::from_rgb(0x0A, 0x0A, 0x0B));

    let bar_w = ((fw - 1.0) / 2.0).max(1.0);
    painter.line_segment([pos2(ox + bar_w, oy), pos2(ox + bar_w, oy + fh)], Stroke::new(1.0_f32, Color32::from_rgb(0x1E, 0x20, 0x24)));

    let unity_y = oy + fh * (1.0 - 0.75);
    painter.line_segment([pos2(ox, unity_y), pos2(ox + fw, unity_y)], Stroke::new(1.0_f32, Color32::from_rgb(0x2A, 0x2D, 0x33)));

    if level > 0.001 {
        let levels = [level, (level * 0.97).min(1.0)];
        let zones: [(f32, f32, Color32); 3] = [
            (0.0, 0.75, Color32::from_rgb(0x2C, 0xE6, 0x4B)),
            (0.75, 0.90, Color32::from_rgb(0xC8, 0xE6, 0x2C)),
            (0.90, 1.0, Color32::from_rgb(0xFF, 0x3B, 0x30)),
        ];
        for (ch, lv) in levels.iter().enumerate() {
            let bx = ox + ch as f32 * (bar_w + 1.0);
            for (lo, hi, col) in zones {
                if *lv <= lo {
                    break;
                }
                let top = lv.min(hi);
                let y0 = oy + fh * (1.0 - top);
                let y1 = oy + fh * (1.0 - lo);
                painter.rect_filled(
                    Rect::from_min_max(pos2(bx, y0), pos2(bx + bar_w, y1)),
                    0.0,
                    col,
                );
            }
            let peak_y = (oy + fh * (1.0 - lv)).clamp(oy, oy + fh - 1.5);
            painter.rect_filled(
                Rect::from_min_max(pos2(bx, peak_y), pos2(bx + bar_w, peak_y + 1.5)),
                0.0,
                Color32::from_rgb(0xFF, 0x9E, 0x2C),
            );
        }
    }
}

pub const ROUTE_FX_BASE: usize = 1000;

pub fn route_dest_label(id: usize, is_master: bool, track_names: &[String]) -> String {
    if is_master {
        return "Out 1/2".to_string();
    }
    if id == 0 {
        return "Master".to_string();
    }
    if id >= ROUTE_FX_BASE {
        return format!("FX {}", id - ROUTE_FX_BASE + 1);
    }
    track_names
        .get(id)
        .cloned()
        .unwrap_or_else(|| format!("Track {}", id))
}

pub fn route_options(app: &AppState, target: StripTarget) -> Vec<(usize, String)> {
    if target == StripTarget::Master {
        return vec![(0, "Out 1/2".to_string())];
    }
    let mut out = vec![(0, "Master".to_string())];
    let fx_count = app.fx_tracks.len().max(1);
    if !matches!(target, StripTarget::Fx(_)) {
        for n in 0..fx_count {
            out.push((ROUTE_FX_BASE + n, format!("FX {}", n + 1)));
        }
    }
    let (tracks, own): (&Vec<Track>, Option<usize>) = match target {
        StripTarget::Live(idx) => (&app.live_tracks, Some(idx + 1)),
        StripTarget::Studio(idx) => (&app.studio_tracks, Some(idx)),
        _ => (app.tracks(), None),
    };
    for (i, t) in tracks.iter().enumerate().skip(1) {
        if Some(i) == own || t.is_master {
            continue;
        }
        out.push((i, t.name.clone()));
    }
    out
}


/// Layout progresivo del Show Mixer Panel inferior (estilo Bitwig Studio).
/// A medida que el usuario arrastra el splitter hacia arriba, revela
/// progresivamente: Sends -> I/O -> Devices -> lectura numérica dB + fader elástico.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BottomMixerLayout {
    pub header_h: f32,
    pub devices_h: f32,
    pub sends_h: f32,
    pub io_h: f32,
    pub show_devices: bool,
    pub show_sends: bool,
    pub show_io: bool,
    pub show_db_readout: bool,
    pub fader_bay_h: f32,
}

impl BottomMixerLayout {
    pub const HEADER_H: f32 = 34.0;
    pub const DEVICES_H: f32 = 46.0;
    pub const SENDS_H_SINGLE: f32 = 36.0;
    pub const SENDS_H_MULTI: f32 = 42.0;
    pub const IO_H: f32 = 34.0;
    pub const CONTROLS_BASE_H: f32 = 42.0;
    pub const MIN_FADER_H: f32 = 52.0;
    pub const DB_READOUT_H: f32 = 14.0;
    pub const DB_READOUT_THRESHOLD_H: f32 = 86.0;

    pub fn compute(
        available_h: f32,
        want_devices: bool,
        want_sends: bool,
        want_io: bool,
        fx_count: usize,
    ) -> Self {
        let sends_box_h = if fx_count > 1 {
            Self::SENDS_H_MULTI
        } else {
            Self::SENDS_H_SINGLE
        };
        let mut used = Self::HEADER_H + Self::CONTROLS_BASE_H + Self::MIN_FADER_H + 4.0;

        let show_sends = want_sends && available_h >= used + sends_box_h + 1.0;
        if show_sends {
            used += sends_box_h + 1.0;
        }

        let show_io = want_io && available_h >= used + Self::IO_H + 1.0;
        if show_io {
            used += Self::IO_H + 1.0;
        }

        let show_devices = want_devices && available_h >= used + Self::DEVICES_H + 1.0;
        if show_devices {
            used += Self::DEVICES_H + 1.0;
        }

        let raw_fader_h = (Self::MIN_FADER_H + (available_h - used).max(0.0)).max(Self::MIN_FADER_H);
        let show_db_readout = raw_fader_h >= Self::DB_READOUT_THRESHOLD_H;
        let fader_bay_h = if show_db_readout {
            (raw_fader_h - Self::DB_READOUT_H).max(Self::MIN_FADER_H)
        } else {
            raw_fader_h
        };

        Self {
            header_h: Self::HEADER_H,
            devices_h: Self::DEVICES_H,
            sends_h: sends_box_h,
            io_h: Self::IO_H,
            show_devices,
            show_sends,
            show_io,
            show_db_readout,
            fader_bay_h,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum BottomStripKind {
    User(usize),
    Fx(usize),
    Master,
}

fn bottom_strip_track<'a>(state: &'a AppState, kind: BottomStripKind) -> &'a Track {
    match kind {
        BottomStripKind::Master => &state.tracks()[0],
        BottomStripKind::User(i) => &state.tracks()[i],
        BottomStripKind::Fx(i) => &state.fx_tracks[i],
    }
}

fn bottom_strip_track_mut<'a>(state: &'a mut AppState, kind: BottomStripKind) -> &'a mut Track {
    match kind {
        BottomStripKind::Master => &mut state.tracks_mut()[0],
        BottomStripKind::User(i) => &mut state.tracks_mut()[i],
        BottomStripKind::Fx(i) => &mut state.fx_tracks[i],
    }
}

#[allow(clippy::too_many_arguments)]
fn render_bottom_strip(
    ui: &mut Ui,
    state: &mut AppState,
    kind: BottomStripKind,
    layout: &BottomMixerLayout,
    fx_labels: &[String],
    track_names: &[String],
    selected_track_idx: &mut usize,
    selected_fx_idx: &mut Option<usize>,
    fx_to_delete: &mut Option<usize>,
) {
    use crate::ui::bitwig_kit::{
        capsule_icon_button, capsule_text_button, fader_horizontal_range,
        fader_vertical_track_vol, rotary_knob, stereo_meter_bar, JoinSide,
    };
    use crate::ui::{fonts, icons};

    let strip_w = BOTTOM_MIXER_TRACK_WIDTH;
    let is_master = matches!(kind, BottomStripKind::Master);
    let is_fx = matches!(kind, BottomStripKind::Fx(_));
    let user_idx = match kind {
        BottomStripKind::User(i) => Some(i),
        _ => None,
    };
    let is_sel = match kind {
        BottomStripKind::Master => selected_fx_idx.is_none() && *selected_track_idx == 0,
        BottomStripKind::User(idx) => selected_fx_idx.is_none() && *selected_track_idx == idx,
        BottomStripKind::Fx(fx_idx) => *selected_fx_idx == Some(fx_idx),
    };

    let (
        name,
        track_color,
        mut vol,
        mut pan,
        mut mute,
        mut solo,
        mut arm,
        sends_list,
        route_dest_id,
        peak,
        effects_list,
    ) = {
        let t = bottom_strip_track(state, kind);
        let peak = match kind {
            BottomStripKind::Master => state.smoothed_master_peak,
            BottomStripKind::User(idx) => state
                .smoothed_track_peaks
                .get(idx.saturating_sub(1))
                .copied()
                .unwrap_or(0.0),
            BottomStripKind::Fx(_) => 0.0,
        };
        let col = if is_master {
            Color32::from_rgb(0x82, 0x84, 0x88)
        } else {
            t.color
        };
        let fx: Vec<(usize, String, bool)> = t
            .effects
            .iter()
            .enumerate()
            .filter(|(_, s)| !s.is_empty_slot())
            .map(|(i, s)| (i, s.name.clone(), s.active))
            .collect();
        (
            t.name.clone(),
            col,
            t.volume,
            t.pan,
            t.mute,
            t.solo,
            t.arm,
            t.sends.clone(),
            t.route_destination_id,
            peak,
            fx,
        )
    };

    let strip_bg = if is_sel {
        Color32::from_rgb(0x34, 0x36, 0x3B)
    } else {
        Color32::from_rgb(0x28, 0x2A, 0x2E)
    };

    egui::Frame::NONE.fill(strip_bg).show(ui, |ui| {
        ui.set_min_width(strip_w);
        ui.set_max_width(strip_w);
        ui.spacing_mut().item_spacing = vec2(0.0, 1.0);

        ui.vertical(|ui| {
            // 1. Cabecera sólida del color de la pista (estilo Bitwig)
            let (hdr_rect, hdr_resp) =
                ui.allocate_exact_size(vec2(strip_w, layout.header_h), Sense::click());
            ui.painter().rect_filled(hdr_rect, 1.0, track_color);
            if is_sel {
                ui.painter().rect_stroke(
                    hdr_rect.shrink(1.0),
                    1.0,
                    Stroke::new(1.5_f32, Color32::WHITE),
                    egui::StrokeKind::Inside,
                );
            }
            let text_col = Color32::from_rgb(0x14, 0x15, 0x18);
            ui.painter().text(
                hdr_rect.center(),
                Align2::CENTER_CENTER,
                &name,
                fonts::semibold(10.5),
                text_col,
            );
            if hdr_resp.clicked() {
                match kind {
                    BottomStripKind::Master => {
                        *selected_track_idx = 0;
                        *selected_fx_idx = None;
                    }
                    BottomStripKind::User(i) => {
                        *selected_track_idx = i;
                        *selected_fx_idx = None;
                    }
                    BottomStripKind::Fx(fx_i) => {
                        *selected_fx_idx = Some(fx_i);
                    }
                }
            }
            if let BottomStripKind::Fx(fx_idx) = kind {
                let del_r = Rect::from_min_size(
                    pos2(hdr_rect.max.x - 14.0, hdr_rect.min.y + 2.0),
                    vec2(12.0, 12.0),
                );
                let del_resp = ui.interact(
                    del_r,
                    ui.id().with(("bottom_fx_del", fx_idx)),
                    Sense::click(),
                );
                ui.painter().text(
                    del_r.center(),
                    Align2::CENTER_CENTER,
                    "×",
                    fonts::semibold(10.0),
                    if del_resp.hovered() {
                        Color32::WHITE
                    } else {
                        Color32::from_rgb(0x28, 0x2A, 0x2E)
                    },
                );
                if del_resp.on_hover_text(format!("Delete {name}")).clicked() {
                    *fx_to_delete = Some(fx_idx);
                }
            }

            // 2. Sección Devices (se revela al agrandar el panel)
            if layout.show_devices {
                let (dev_rect, _) =
                    ui.allocate_exact_size(vec2(strip_w, layout.devices_h), Sense::hover());
                ui.painter()
                    .rect_filled(dev_rect, 0.0, Color32::from_rgb(0x23, 0x25, 0x2A));
                let mut dev_ui = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(dev_rect.shrink2(vec2(4.0, 3.0)))
                        .layout(egui::Layout::top_down(egui::Align::Min)),
                );
                dev_ui.spacing_mut().item_spacing.y = 2.0;

                if effects_list.is_empty() {
                    let (plus_r, plus_resp) =
                        dev_ui.allocate_exact_size(vec2(14.0, 14.0), Sense::click());
                    icons::paint_icon(
                        dev_ui.painter(),
                        Rect::from_center_size(plus_r.center(), vec2(9.0, 9.0)),
                        icons::PLUS,
                        if plus_resp.hovered() {
                            Color32::WHITE
                        } else {
                            Color32::from_rgb(0x88, 0x8C, 0x94)
                        },
                        1.6,
                    );
                    if plus_resp.on_hover_text("Show Device Panel").clicked() {
                        match kind {
                            BottomStripKind::Master => {
                                *selected_track_idx = 0;
                                *selected_fx_idx = None;
                            }
                            BottomStripKind::User(i) => {
                                *selected_track_idx = i;
                                *selected_fx_idx = None;
                            }
                            BottomStripKind::Fx(fx_i) => {
                                *selected_fx_idx = Some(fx_i);
                            }
                        }
                        state.show_dsp_rack = true;
                    }
                } else {
                    for (slot_idx, fx_name, fx_active) in effects_list.iter().take(2) {
                        let short_fx: String = fx_name
                            .strip_prefix("Hikaru ")
                            .unwrap_or(fx_name)
                            .chars()
                            .take(10)
                            .collect();
                        let (chip_r, chip_resp) = dev_ui
                            .allocate_exact_size(vec2(strip_w - 8.0, 15.0), Sense::click());
                        dev_ui.painter().rect_filled(
                            chip_r,
                            2.0,
                            if *fx_active {
                                Color32::from_rgb(0x36, 0x38, 0x3E)
                            } else {
                                Color32::from_rgb(0x23, 0x24, 0x28)
                            },
                        );
                        dev_ui.painter().circle_filled(
                            pos2(chip_r.min.x + 5.0, chip_r.center().y),
                            2.2,
                            if *fx_active { ACCENT_ORANGE } else { TEXT_MUTED },
                        );
                        dev_ui.painter().text(
                            pos2(chip_r.min.x + 10.5, chip_r.center().y),
                            Align2::LEFT_CENTER,
                            short_fx,
                            fonts::semibold(8.5),
                            TEXT_PRIMARY,
                        );
                        if chip_resp.clicked() {
                            match kind {
                                BottomStripKind::Master => {
                                    *selected_track_idx = 0;
                                    *selected_fx_idx = None;
                                }
                                BottomStripKind::User(i) => {
                                    *selected_track_idx = i;
                                    *selected_fx_idx = None;
                                }
                                BottomStripKind::Fx(fx_i) => {
                                    *selected_fx_idx = Some(fx_i);
                                }
                            }
                            state.selected_slot_index = *slot_idx;
                            state.show_dsp_rack = true;
                        }
                    }
                }
            }

            // 3. Sección Sends (visible desde la altura compacta)
            if layout.show_sends {
                let (sends_rect, _) =
                    ui.allocate_exact_size(vec2(strip_w, layout.sends_h), Sense::hover());
                ui.painter()
                    .rect_filled(sends_rect, 0.0, Color32::from_rgb(0x46, 0x48, 0x4E));
                if !is_master && !fx_labels.is_empty() {
                    let knob_size = if fx_labels.len() > 1 { 16.0 } else { 22.0 };
                    let mut s_ui = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(sends_rect.shrink2(vec2(4.0, 2.0)))
                            .layout(egui::Layout::top_down(egui::Align::Min)),
                    );
                    s_ui.spacing_mut().item_spacing.y = 1.0;
                    let mut render_sends_rows = |ui: &mut Ui| {
                        for (fx_i, fx_name) in fx_labels.iter().enumerate() {
                            let is_self_fx = matches!(kind, BottomStripKind::Fx(own) if own == fx_i);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 4.0;
                                let target_id = ROUTE_FX_BASE + fx_i;
                                let mut send_amt = sends_list
                                    .iter()
                                    .find(|s| s.target_id == target_id)
                                    .map(|s| s.amount)
                                    .unwrap_or(0.0);
                                if is_self_fx {
                                    ui.label(
                                        RichText::new("↺")
                                            .font(fonts::regular(10.0))
                                            .color(Color32::from_rgb(0x28, 0x2A, 0x2E)),
                                    )
                                    .on_hover_text(format!("{fx_name} (self-send disabled)"));
                                } else {
                                    ui.label(
                                        RichText::new(fx_name)
                                            .font(fonts::regular(9.0))
                                            .color(Color32::from_rgb(0x14, 0x15, 0x18)),
                                    );
                                    let (s_resp, s_changed) = rotary_knob(
                                        ui,
                                        knob_size,
                                        &mut send_amt,
                                        0.0..=1.0,
                                        0.0,
                                        BW_FADER_AMBER,
                                        false,
                                    );
                                    s_resp.clone().on_hover_text(format!(
                                        "{fx_name} Send ({})",
                                        send_db_text(send_amt)
                                    ));
                                    let handled = !is_fx
                                        && crate::views::remote_controls::handle_mappable_widget(
                                            ui,
                                            state,
                                            &s_resp,
                                            crate::views::remote_controls::RemoteTarget::TrackSend {
                                                track_idx: user_idx.unwrap_or(0),
                                                fx_idx: fx_i,
                                            },
                                        );
                                    if !handled && s_changed {
                                        bottom_strip_track_mut(state, kind)
                                            .set_send_amount(target_id, send_amt);
                                    }
                                }
                            });
                        }
                    };
                    if fx_labels.len() > 2 {
                        ScrollArea::vertical()
                            .id_salt(("bottom_mixer_sends", kind))
                            .max_height(layout.sends_h - 4.0)
                            .show(&mut s_ui, render_sends_rows);
                    } else {
                        render_sends_rows(&mut s_ui);
                    }
                }
            }

            // 4. Sección I/O (se revela al agrandar el panel)
            if layout.show_io {
                let (io_rect, _) =
                    ui.allocate_exact_size(vec2(strip_w, layout.io_h), Sense::hover());
                ui.painter()
                    .rect_filled(io_rect, 0.0, Color32::from_rgb(0x32, 0x34, 0x39));
                let in_label = if is_master || is_fx {
                    "No input"
                } else {
                    "All Ins"
                };
                let out_label = route_dest_label(route_dest_id, is_master, track_names);
                for (row_i, text) in [in_label, out_label.as_str()].into_iter().enumerate() {
                    let pill_r = Rect::from_min_size(
                        pos2(io_rect.min.x + 3.0, io_rect.min.y + 2.0 + row_i as f32 * 16.0),
                        vec2(strip_w - 6.0, 14.0),
                    );
                    ui.painter()
                        .rect_filled(pill_r, 1.5, Color32::from_rgb(0x46, 0x48, 0x4F));
                    ui.painter().text(
                        pos2(pill_r.min.x + 4.0, pill_r.center().y),
                        Align2::LEFT_CENTER,
                        text,
                        fonts::regular(9.0),
                        Color32::from_rgb(0xE8, 0xEA, 0xEE),
                    );
                    let caret_r = Rect::from_min_size(
                        pos2(pill_r.max.x - 11.0, pill_r.min.y + 2.5),
                        vec2(8.0, 8.0),
                    );
                    icons::paint_caret_down(
                        ui.painter(),
                        caret_r,
                        Color32::from_rgb(0x18, 0x19, 0x1C),
                    );
                }
            }

            // 5. Cápsulas [● | S | M] + Pan + (dB opcional) + Escala dB + Meter + Fader
            egui::Frame::NONE
                .fill(strip_bg)
                .inner_margin(egui::Margin::symmetric(4, 3))
                .show(ui, |ui| {
                    let inner_w = strip_w - 8.0;
                    ui.set_min_width(inner_w);
                    ui.set_max_width(inner_w);
                    ui.spacing_mut().item_spacing.y = 3.0;

                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        if let Some(u_idx) = user_idx {
                            let seg_w = (inner_w / 3.0).floor();
                            if capsule_icon_button(
                                ui,
                                vec2(seg_w, 18.0),
                                arm,
                                REC_RED,
                                JoinSide::Left,
                                |p, r, fg| icons::paint_record_circle(p, r, fg, true),
                            )
                            .on_hover_text("Record Arm")
                            .clicked()
                            {
                                arm = !arm;
                                state.tracks_mut()[u_idx].arm = arm;
                            }
                            if capsule_text_button(
                                ui,
                                vec2(seg_w, 18.0),
                                "S",
                                9.5,
                                solo,
                                SOLO_YELLOW,
                                JoinSide::Middle,
                                false,
                            )
                            .on_hover_text("Solo")
                            .clicked()
                            {
                                solo = !solo;
                                state.tracks_mut()[u_idx].solo = solo;
                                let m_idx = u_idx.saturating_sub(1);
                                if let Some(mt) = state.matrix_state.tracks.get_mut(m_idx) {
                                    mt.soloed = solo;
                                }
                                state.audio_proxy.send(GuiCommand::SetTrackSolo {
                                    track_idx: m_idx,
                                    solo,
                                });
                            }
                            if capsule_text_button(
                                ui,
                                vec2(seg_w, 18.0),
                                "M",
                                9.5,
                                mute,
                                MUTE_BLUE,
                                JoinSide::Right,
                                false,
                            )
                            .on_hover_text("Mute")
                            .clicked()
                            {
                                mute = !mute;
                                state.tracks_mut()[u_idx].mute = mute;
                                let m_idx = u_idx.saturating_sub(1);
                                if let Some(mt) = state.matrix_state.tracks.get_mut(m_idx) {
                                    mt.muted = mute;
                                }
                                state.audio_proxy.send(GuiCommand::SetTrackMute {
                                    track_idx: m_idx,
                                    mute,
                                });
                            }
                        } else {
                            let seg_w = (inner_w / 2.0).floor();
                            if capsule_text_button(
                                ui,
                                vec2(seg_w, 18.0),
                                "S",
                                9.5,
                                solo,
                                SOLO_YELLOW,
                                JoinSide::Left,
                                false,
                            )
                            .on_hover_text("Solo")
                            .clicked()
                            {
                                solo = !solo;
                                bottom_strip_track_mut(state, kind).solo = solo;
                            }
                            if capsule_text_button(
                                ui,
                                vec2(seg_w, 18.0),
                                "M",
                                9.5,
                                mute,
                                MUTE_BLUE,
                                JoinSide::Right,
                                false,
                            )
                            .on_hover_text("Mute")
                            .clicked()
                            {
                                mute = !mute;
                                bottom_strip_track_mut(state, kind).mute = mute;
                            }
                        }
                    });

                    // Pan bipolar
                    let (pan_resp, pan_changed) = fader_horizontal_range(
                        ui,
                        vec2(inner_w, 13.0),
                        &mut pan,
                        -1.0..=1.0,
                        0.0,
                        BW_FADER_AMBER,
                        BW_FADER_ORANGE,
                        true,
                    );
                    pan_resp.clone().on_hover_text("Pan (double-click to center)");
                    let pan_mapped = crate::views::remote_controls::handle_mappable_widget(
                        ui,
                        state,
                        &pan_resp,
                        match kind {
                            BottomStripKind::Master => {
                                crate::views::remote_controls::RemoteTarget::MasterPan
                            }
                            BottomStripKind::User(ti) => {
                                crate::views::remote_controls::RemoteTarget::TrackPan { track_idx: ti }
                            }
                            BottomStripKind::Fx(fi) => {
                                crate::views::remote_controls::RemoteTarget::FxTrackPan { fx_idx: fi }
                            }
                        },
                    );
                    if !pan_mapped && pan_changed {
                        bottom_strip_track_mut(state, kind).pan = pan;
                        if let Some(u_idx) = user_idx {
                            let m_idx = u_idx.saturating_sub(1);
                            if let Some(mt) = state.matrix_state.tracks.get_mut(m_idx) {
                                mt.pan = pan;
                            }
                            state.audio_proxy.send(GuiCommand::SetTrackPan {
                                track_idx: m_idx,
                                pan,
                            });
                        }
                    }

                    // Lectura numérica dB (aparece al extender la bahía del fader)
                    if layout.show_db_readout {
                        let (db_row, _) =
                            ui.allocate_exact_size(vec2(inner_w, layout.db_readout_h()), Sense::hover());
                        let (pk_txt, pk_clip) = peak_db_readout(peak);
                        ui.painter().text(
                            pos2(db_row.min.x + 1.0, db_row.center().y),
                            Align2::LEFT_CENTER,
                            pk_txt,
                            fonts::lcd(9.0),
                            if pk_clip {
                                REC_RED
                            } else {
                                Color32::from_rgb(0x88, 0x8C, 0x94)
                            },
                        );
                        ui.painter().text(
                            pos2(db_row.max.x - 1.0, db_row.center().y),
                            Align2::RIGHT_CENTER,
                            db_text(vol),
                            fonts::lcd(9.5),
                            BW_FADER_ORANGE,
                        );
                    }

                    // Escala dB + Stereo Meter GPU + Fader Vertical GPU
                    let bay_h = (layout.fader_bay_h - 4.0).max(40.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 3.0;

                        let (scale_r, _) =
                            ui.allocate_exact_size(vec2(14.0, bay_h), Sense::hover());
                        for (t_norm, lbl) in [
                            (0.75_f32, "0"),
                            (0.66, "6"),
                            (0.55, "12"),
                            (0.35, "24"),
                            (0.20, "36"),
                            (0.03, "∞"),
                        ] {
                            let y = scale_r.max.y - scale_r.height() * t_norm;
                            ui.painter().text(
                                pos2(scale_r.max.x - 1.0, y),
                                Align2::RIGHT_CENTER,
                                lbl,
                                fonts::regular(7.5),
                                Color32::from_rgb(0x8C, 0x90, 0x98),
                            );
                        }

                        let peak_r = (peak * 0.96).clamp(0.0, 1.0);
                        stereo_meter_bar(
                            ui,
                            vec2(13.0, bay_h),
                            [
                                peak,
                                peak_r,
                                (peak * 1.04).min(1.0),
                                (peak_r * 1.04).min(1.0),
                            ],
                        );

                        let fader_w = (inner_w - 33.0).max(30.0);
                        let (vol_resp, vol_changed) =
                            fader_vertical_track_vol(ui, vec2(fader_w, bay_h), &mut vol, 0.75);
                        let vol_mapped = crate::views::remote_controls::handle_mappable_widget(
                            ui,
                            state,
                            &vol_resp,
                            match kind {
                                BottomStripKind::Master => {
                                    crate::views::remote_controls::RemoteTarget::MasterVolume
                                }
                                BottomStripKind::User(ti) => {
                                    crate::views::remote_controls::RemoteTarget::TrackVolume {
                                        track_idx: ti,
                                    }
                                }
                                BottomStripKind::Fx(fi) => {
                                    crate::views::remote_controls::RemoteTarget::FxTrackVolume {
                                        fx_idx: fi,
                                    }
                                }
                            },
                        );
                        if !vol_mapped && vol_changed {
                            bottom_strip_track_mut(state, kind).volume = vol;
                            if is_master {
                                state.audio_proxy.send(GuiCommand::SetMasterVolume {
                                    volume_db: vol,
                                });
                            } else if let Some(u_idx) = user_idx {
                                let m_idx = u_idx.saturating_sub(1);
                                if let Some(mt) = state.matrix_state.tracks.get_mut(m_idx) {
                                    mt.volume = vol;
                                }
                                state.audio_proxy.send(GuiCommand::SetTrackVolume {
                                    track_idx: m_idx,
                                    volume_db: vol,
                                });
                            }
                        }
                    });
                });
        });
    });
}

impl BottomMixerLayout {
    fn db_readout_h(&self) -> f32 {
        Self::DB_READOUT_H
    }
}

pub fn render_bottom_panel(ui: &mut Ui, state: &mut AppState) {
    use crate::ui::bitwig_kit::{capsule_text_button, JoinSide};
    use crate::ui::{fonts, icons};

    let available_h = ui.available_height().max(BOTTOM_MIXER_MIN_HEIGHT - 5.0);
    let fx_labels: Vec<String> = state.fx_tracks.iter().map(|t| t.name.clone()).collect();
    let track_names: Vec<String> = state.tracks().iter().map(|t| t.name.clone()).collect();
    let layout = BottomMixerLayout::compute(
        available_h,
        state.bottom_mixer_show_devices,
        state.bottom_mixer_show_sends,
        state.bottom_mixer_show_io,
        fx_labels.len(),
    );

    let tracks_count = state.tracks().len();
    let mut selected_track_idx = state.selected_track_index;
    let mut selected_fx_idx = state.selected_fx_index;
    let mut fx_to_delete: Option<usize> = None;
    let mut add_track_clicked = false;

    let bg_rect = ui.available_rect_before_wrap();
    ui.painter().rect_filled(bg_rect, 0.0, BW_DARK_WELL);

    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing = vec2(1.0, 0.0);

        // 1. Barra lateral izquierda con leyendas alineadas + toggles de sección estilo Bitwig
        ui.vertical(|ui| {
            ui.set_min_width(BOTTOM_MIXER_SIDEBAR_WIDTH);
            ui.set_max_width(BOTTOM_MIXER_SIDEBAR_WIDTH);
            ui.spacing_mut().item_spacing.y = 1.0;

            let (hdr_r, _) =
                ui.allocate_exact_size(vec2(BOTTOM_MIXER_SIDEBAR_WIDTH, layout.header_h), Sense::hover());
            ui.painter()
                .rect_filled(hdr_r, 0.0, Color32::from_rgb(0x23, 0x25, 0x2A));

            let mut paint_legend_band = |label: &str, h: f32, fill: Color32| {
                let (r, _) =
                    ui.allocate_exact_size(vec2(BOTTOM_MIXER_SIDEBAR_WIDTH, h), Sense::hover());
                ui.painter().rect_filled(r, 0.0, fill);
                ui.painter().text(
                    pos2(r.max.x - 6.0, r.center().y),
                    Align2::RIGHT_CENTER,
                    label,
                    fonts::regular(9.5),
                    Color32::from_rgb(0xB4, 0xB6, 0xBC),
                );
            };

            if layout.show_devices {
                paint_legend_band("Devices", layout.devices_h, Color32::from_rgb(0x2C, 0x2E, 0x33));
            }
            if layout.show_sends {
                paint_legend_band("Sends", layout.sends_h, Color32::from_rgb(0x36, 0x38, 0x3E));
            }
            if layout.show_io {
                paint_legend_band("I/O", layout.io_h, Color32::from_rgb(0x2C, 0x2E, 0x33));
            }

            let bottom_side_h = ui.available_height().max(40.0);
            egui::Frame::NONE
                .fill(Color32::from_rgb(0x19, 0x1A, 0x1E))
                .inner_margin(egui::Margin::symmetric(4, 4))
                .show(ui, |ui| {
                    ui.set_min_size(vec2(BOTTOM_MIXER_SIDEBAR_WIDTH - 8.0, bottom_side_h - 8.0));
                    ui.vertical_centered(|ui| {
                        ui.spacing_mut().item_spacing.y = 3.0;
                        let btn_w = BOTTOM_MIXER_SIDEBAR_WIDTH - 10.0;
                        if capsule_text_button(
                            ui,
                            vec2(btn_w, 16.0),
                            "Devices",
                            8.5,
                            state.bottom_mixer_show_devices,
                            BW_FADER_AMBER,
                            JoinSide::Standalone,
                            false,
                        )
                        .on_hover_text("Toggle Devices section")
                        .clicked()
                        {
                            state.bottom_mixer_show_devices = !state.bottom_mixer_show_devices;
                        }

                        if capsule_text_button(
                            ui,
                            vec2(btn_w, 16.0),
                            "Sends",
                            8.5,
                            state.bottom_mixer_show_sends,
                            BW_FADER_AMBER,
                            JoinSide::Standalone,
                            false,
                        )
                        .on_hover_text("Toggle Sends section")
                        .clicked()
                        {
                            state.bottom_mixer_show_sends = !state.bottom_mixer_show_sends;
                        }

                        if capsule_text_button(
                            ui,
                            vec2(btn_w, 16.0),
                            "I/O",
                            8.5,
                            state.bottom_mixer_show_io,
                            BW_FADER_AMBER,
                            JoinSide::Standalone,
                            false,
                        )
                        .on_hover_text("Toggle I/O section")
                        .clicked()
                        {
                            state.bottom_mixer_show_io = !state.bottom_mixer_show_io;
                        }

                        if capsule_text_button(
                            ui,
                            vec2(btn_w, 16.0),
                            "+ FX",
                            8.5,
                            false,
                            BW_FADER_ORANGE,
                            JoinSide::Standalone,
                            false,
                        )
                        .on_hover_text("Add FX Send Bus")
                        .clicked()
                        {
                            let new_idx = state.add_fx_track();
                            selected_fx_idx = Some(new_idx);
                        }
                    });
                });
        });

        // 2. Pistas de usuario a la izquierda + `+` + vacío negro + FX y Master fijados a la derecha
        let viewport_w = ui.available_width();
        ScrollArea::horizontal().auto_shrink([false; 2]).show(ui, |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 1.0;

                let mut used_user_w = 0.0_f32;
                for idx in 1..tracks_count {
                    if !is_track_visible(state.tracks(), idx) {
                        continue;
                    }
                    render_bottom_strip(
                        ui,
                        state,
                        BottomStripKind::User(idx),
                        &layout,
                        &fx_labels,
                        &track_names,
                        &mut selected_track_idx,
                        &mut selected_fx_idx,
                        &mut fx_to_delete,
                    );
                    used_user_w += BOTTOM_MIXER_TRACK_WIDTH + 1.0;
                }

                // Botón `+` (Add Instrument Track) junto a la última pista de usuario
                ui.vertical(|ui| {
                    ui.set_min_width(24.0);
                    ui.set_max_width(24.0);
                    let (plus_rect, plus_resp) =
                        ui.allocate_exact_size(vec2(22.0, layout.header_h), Sense::click());
                    ui.painter().rect_filled(
                        plus_rect,
                        1.5,
                        if plus_resp.hovered() {
                            Color32::from_rgb(0x28, 0x2A, 0x30)
                        } else {
                            Color32::from_rgb(0x15, 0x16, 0x19)
                        },
                    );
                    icons::paint_icon(
                        ui.painter(),
                        Rect::from_center_size(plus_rect.center(), vec2(11.0, 11.0)),
                        icons::PLUS,
                        if plus_resp.hovered() {
                            Color32::WHITE
                        } else {
                            Color32::from_rgb(0x9A, 0x9E, 0xA6)
                        },
                        1.8,
                    );
                    if plus_resp.on_hover_text("Add Instrument Track").clicked() {
                        add_track_clicked = true;
                    }
                });
                used_user_w += 25.0;

                if tracks_count > 0 {
                    let fx_count = state.fx_tracks.len();
                    let pinned_right_w =
                        (fx_count as f32 + 1.0) * (BOTTOM_MIXER_TRACK_WIDTH + 1.0);
                    let void_w = (viewport_w - used_user_w - pinned_right_w - 2.0).max(8.0);
                    let void_h = ui.available_height().max(1.0);
                    let _ = ui.allocate_exact_size(vec2(void_w, void_h), Sense::hover());

                    for fx_idx in 0..fx_count {
                        render_bottom_strip(
                            ui,
                            state,
                            BottomStripKind::Fx(fx_idx),
                            &layout,
                            &fx_labels,
                            &track_names,
                            &mut selected_track_idx,
                            &mut selected_fx_idx,
                            &mut fx_to_delete,
                        );
                    }

                    render_bottom_strip(
                        ui,
                        state,
                        BottomStripKind::Master,
                        &layout,
                        &fx_labels,
                        &track_names,
                        &mut selected_track_idx,
                        &mut selected_fx_idx,
                        &mut fx_to_delete,
                    );
                }
            });
        });
    });

    state.selected_track_index = selected_track_idx;
    state.selected_fx_index = selected_fx_idx;
    if add_track_clicked {
        state.popup_browser.open_new_instrument();
    }
    if let Some(fx_idx) = fx_to_delete {
        state.delete_fx_track(fx_idx);
    }
}
