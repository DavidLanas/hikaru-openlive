// crates/hikaru_gui/src/views/hikaru_native_plugins/hikaru_opendynamics/mod.rs
//
// **Hikaru OpenDynamics**: panel nativo estilo Bitwig Studio `Dynamics`
// para compresión/expansión dual-banda (Low + High), Sidechain externo
// (Pre/Post por pista) y cadena anidada `Sc FX`.

use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock};

use egui::{
    pos2, vec2, Align2, Color32, CornerRadius, CursorIcon, Painter, Pos2, Rect, Sense, Stroke,
};
use hikaru_dsp::effects::open_dynamics::{
    format_ratio_label, telemetry_reg, DetectorMode, OpenDynamicsParams,
    OpenDynamicsTelemetrySnapshot, SidechainSource, DYN_DISPLAY_HISTORY, DYN_MAX_ATTACK_MS,
    DYN_MAX_GAIN_DB, DYN_MAX_KNEE_DB, DYN_MAX_RELEASE_MS, DYN_MAX_THRESH_DB, DYN_MIN_ATTACK_MS,
    DYN_MIN_GAIN_DB, DYN_MIN_RELEASE_MS, DYN_MIN_THRESH_DB, DYN_PARAM_ATTACK_MS, DYN_PARAM_COUNT,
    DYN_PARAM_DETECTOR_MODE, DYN_PARAM_HI_KNEE, DYN_PARAM_HI_RATIO, DYN_PARAM_HI_THRESH,
    DYN_PARAM_LO_KNEE, DYN_PARAM_LO_RATIO, DYN_PARAM_LO_THRESH, DYN_PARAM_OUTPUT_DB,
    DYN_PARAM_RELEASE_MS, DYN_PARAM_SC_GAIN_DB, DYN_PARAM_SC_SOURCE,
};

use crate::app::AppState;
use crate::ui::fonts;

pub const OPENDYNAMICS_CARD_WIDTH: f32 = 348.0;

const COL_PANEL_BG: Color32 = Color32::from_rgb(0x2B, 0x2D, 0x32);
const COL_DISPLAY_BG: Color32 = Color32::from_rgb(0x14, 0x16, 0x1A);
const COL_CTRL_BG: Color32 = Color32::from_rgb(0x3B, 0x3D, 0x43);
const COL_CTRL_BORDER: Color32 = Color32::from_rgb(0x1B, 0x1D, 0x21);
const COL_TEXT_DIM: Color32 = Color32::from_rgb(0xA8, 0xAE, 0xB8);
const COL_ORANGE: Color32 = Color32::from_rgb(0xF5, 0x7A, 0x1A);
const COL_CYAN: Color32 = Color32::from_rgb(0x3D, 0x9E, 0xF5);
const COL_KNEE_SHADE: Color32 = Color32::from_rgba_premultiplied(0x28, 0x52, 0x7A, 70);
const COL_METER_GREEN: Color32 = Color32::from_rgb(0x52, 0xC4, 0x6A);
const COL_RED_TICK: Color32 = Color32::from_rgb(0xD9, 0x3A, 0x3A);

pub fn is_opendynamics_name(name: &str) -> bool {
    matches!(
        name,
        "Hikaru OpenDynamics" | "OpenDynamics" | "Dynamics" | "Hikaru Dynamics"
    )
}

#[derive(Clone)]
struct DynamicsSlotUiState {
    params: OpenDynamicsParams,
    sc_fx_open: bool,
    last_snapshot: OpenDynamicsTelemetrySnapshot,
}

impl Default for DynamicsSlotUiState {
    fn default() -> Self {
        Self {
            params: OpenDynamicsParams::default(),
            sc_fx_open: false,
            last_snapshot: OpenDynamicsTelemetrySnapshot::default(),
        }
    }
}

fn ui_states() -> &'static Mutex<HashMap<(usize, usize), DynamicsSlotUiState>> {
    static MAP: OnceLock<Mutex<HashMap<(usize, usize), DynamicsSlotUiState>>> = OnceLock::new();
    MAP.get_or_init(|| Mutex::new(HashMap::new()))
}

fn synced_slots() -> &'static Mutex<HashSet<(usize, usize)>> {
    static SET: OnceLock<Mutex<HashSet<(usize, usize)>>> = OnceLock::new();
    SET.get_or_init(|| Mutex::new(HashSet::new()))
}

pub fn is_sc_fx_open(track_idx: usize, slot_idx: usize) -> bool {
    ui_states()
        .lock()
        .ok()
        .and_then(|m| m.get(&(track_idx, slot_idx)).map(|s| s.sc_fx_open))
        .unwrap_or(false)
}

pub fn cleanup_slot_state(track_idx: usize, slot_idx: usize) {
    if let Ok(mut m) = ui_states().lock() {
        m.remove(&(track_idx, slot_idx));
    }
    if let Ok(mut s) = synced_slots().lock() {
        s.remove(&(track_idx, slot_idx));
    }
}

fn send_param(app: &mut AppState, engine_track_idx: usize, slot_idx: usize, param_id: u32, val: f32) {
    app.audio_proxy.send(crate::audio_proxy::GuiCommand::SetExternalPluginParam {
        track_idx: engine_track_idx,
        slot_idx,
        param_id,
        value: val.clamp(0.0, 1.0),
    });
}

fn push_all_params(
    app: &mut AppState,
    engine_track_idx: usize,
    slot_idx: usize,
    params: &OpenDynamicsParams,
) {
    for id in 0..(DYN_PARAM_COUNT as u32) {
        if let Some(v) = params.get_normalized(id) {
            send_param(app, engine_track_idx, slot_idx, id, v);
        }
    }
}

fn draw_bitwig_knob(
    ui: &mut egui::Ui,
    id_seed: (&str, usize, usize),
    norm: &mut f32,
    default_norm: f32,
    label: &str,
    tooltip_val: String,
    radius: f32,
    accent: Color32,
    bipolar: bool,
) -> bool {
    let mut changed = false;
    let total_w = (radius * 2.0 + 10.0).max(34.0);
    let total_h = radius * 2.0 + 13.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(total_w, total_h), Sense::click_and_drag());
    let center = pos2(rect.center().x, rect.min.y + radius + 1.0);

    if resp.double_clicked() {
        *norm = default_norm;
        changed = true;
    } else if resp.dragged() {
        let sens = if ui.input(|i| i.modifiers.shift) {
            0.0015
        } else {
            0.0055
        };
        let delta = -resp.drag_delta().y * sens;
        if delta.abs() > 1e-6 {
            *norm = (*norm + delta).clamp(0.0, 1.0);
            changed = true;
        }
    }

    let p = ui.painter();
    let start_ang = std::f32::consts::PI * 0.75;
    let sweep = std::f32::consts::PI * 1.5;
    let cur_ang = start_ang + (*norm).clamp(0.0, 1.0) * sweep;

    // Pista de arco de fondo
    let arc_r = radius - 1.5;
    let bg_pts: Vec<Pos2> = (0..=24)
        .map(|i| {
            let a = start_ang + (i as f32 / 24.0) * sweep;
            pos2(center.x + a.cos() * arc_r, center.y + a.sin() * arc_r)
        })
        .collect();
    p.add(egui::Shape::line(
        bg_pts,
        Stroke::new(2.0, Color32::from_rgb(0x1B, 0x1D, 0x22)),
    ));

    // Arco activo
    let (a0, a1) = if bipolar {
        let mid = start_ang + 0.5 * sweep;
        if cur_ang >= mid {
            (mid, cur_ang)
        } else {
            (cur_ang, mid)
        }
    } else {
        (start_ang, cur_ang)
    };
    if (a1 - a0).abs() > 0.01 {
        let steps = 16;
        let act_pts: Vec<Pos2> = (0..=steps)
            .map(|i| {
                let a = a0 + (i as f32 / steps as f32) * (a1 - a0);
                pos2(center.x + a.cos() * arc_r, center.y + a.sin() * arc_r)
            })
            .collect();
        p.add(egui::Shape::line(act_pts, Stroke::new(2.2, accent)));
    }

    // Cuerpo del knob
    p.circle_filled(center, radius - 4.0, Color32::from_rgb(0x3E, 0x41, 0x48));
    p.circle_stroke(
        center,
        radius - 4.0,
        Stroke::new(1.0, Color32::from_rgb(0x1A, 0x1C, 0x20)),
    );

    // Puntero
    let ptr_r0 = 2.0;
    let ptr_r1 = radius - 5.0;
    p.line_segment(
        [
            pos2(center.x + cur_ang.cos() * ptr_r0, center.y + cur_ang.sin() * ptr_r0),
            pos2(center.x + cur_ang.cos() * ptr_r1, center.y + cur_ang.sin() * ptr_r1),
        ],
        Stroke::new(1.6, Color32::WHITE),
    );

    // Etiqueta inferior
    p.text(
        pos2(rect.center().x, rect.max.y - 5.5),
        Align2::CENTER_CENTER,
        label,
        fonts::regular(8.5),
        COL_TEXT_DIM,
    );

    let _ = id_seed;
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::ResizeVertical);
        resp.on_hover_text(format!("{label}: {tooltip_val}"));
    }
    changed
}

fn draw_transfer_curve(
    ui: &mut egui::Ui,
    rect: Rect,
    params: &mut OpenDynamicsParams,
    snap: &OpenDynamicsTelemetrySnapshot,
) -> (bool, bool) {
    let mut lo_changed = false;
    let mut hi_changed = false;

    let p = ui.painter();
    p.rect_filled(rect, 2.0, COL_DISPLAY_BG);
    p.rect_stroke(rect, 2.0, Stroke::new(1.0, COL_CTRL_BORDER), egui::StrokeKind::Inside);

    let db_min = DYN_MIN_THRESH_DB;
    let db_max = DYN_MAX_THRESH_DB;
    let map_x = |db: f32| -> f32 {
        let t = ((db - db_min) / (db_max - db_min)).clamp(0.0, 1.0);
        rect.min.x + t * rect.width()
    };
    let map_y = |db: f32| -> f32 {
        let t = ((db - db_min) / (db_max - db_min)).clamp(0.0, 1.0);
        rect.max.y - t * rect.height()
    };

    // Grilla 6x6 (-50, -40, -30, -20, -10)
    let grid_col = Color32::from_rgb(0x22, 0x25, 0x2B);
    for step in 1..6 {
        let db = db_min + (step as f32) * 10.0;
        let gx = map_x(db);
        let gy = map_y(db);
        p.line_segment([pos2(gx, rect.min.y), pos2(gx, rect.max.y)], Stroke::new(1.0, grid_col));
        p.line_segment([pos2(rect.min.x, gy), pos2(rect.max.x, gy)], Stroke::new(1.0, grid_col));
    }

    // Zonas sombreadas de knee y líneas de threshold
    let lo_x = map_x(params.lo_thresh_db);
    let hi_x = map_x(params.hi_thresh_db);
    let lo_k_px = (params.lo_knee_db / (db_max - db_min)) * rect.width() * 0.5;
    let hi_k_px = (params.hi_knee_db / (db_max - db_min)) * rect.width() * 0.5;

    let lo_band = Rect::from_min_max(
        pos2((lo_x - lo_k_px.max(2.0)).max(rect.min.x), rect.min.y + 1.0),
        pos2((lo_x + lo_k_px.max(2.0)).min(rect.max.x), rect.max.y - 1.0),
    );
    p.rect_filled(lo_band, 0.0, COL_KNEE_SHADE);

    let hi_band = Rect::from_min_max(
        pos2((hi_x - hi_k_px.max(2.0)).max(rect.min.x), rect.min.y + 1.0),
        pos2((hi_x + hi_k_px.max(2.0)).min(rect.max.x), rect.max.y - 1.0),
    );
    p.rect_filled(hi_band, 0.0, COL_KNEE_SHADE);

    let thresh_line_col = Color32::from_rgb(0x46, 0x7A, 0xB0);
    p.line_segment(
        [pos2(lo_x, rect.min.y), pos2(lo_x, rect.max.y)],
        Stroke::new(1.0, thresh_line_col),
    );
    p.line_segment(
        [pos2(hi_x, rect.min.y), pos2(hi_x, rect.max.y)],
        Stroke::new(1.0, thresh_line_col),
    );

    // Curva de transferencia naranja
    let samples = 64;
    let pts: Vec<Pos2> = (0..=samples)
        .map(|i| {
            let in_db = db_min + (i as f32 / samples as f32) * (db_max - db_min);
            let out_db = params.eval_transfer_db(in_db).clamp(db_min, db_max);
            pos2(map_x(in_db), map_y(out_db))
        })
        .collect();
    p.add(egui::Shape::line(pts, Stroke::new(1.7, COL_ORANGE)));

    // Punto vivo de señal detectada
    if snap.env_in_db > db_min + 1.0 {
        let dot_in = snap.env_in_db.clamp(db_min, db_max);
        let dot_out = params.eval_transfer_db(dot_in).clamp(db_min, db_max);
        p.circle_filled(pos2(map_x(dot_in), map_y(dot_out)), 2.8, Color32::WHITE);
    }

    // Interacción directa sobre las líneas de Lo/Hi Threshold
    let resp = ui.interact(rect, ui.id().with("dyn_curve_drag"), Sense::click_and_drag());
    if resp.hovered() || resp.dragged() {
        if let Some(pos) = resp.hover_pos() {
            if (pos.x - lo_x).abs() < 8.0 || (pos.x - hi_x).abs() < 8.0 {
                ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
            }
        }
    }
    if resp.dragged() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let db = db_min + ((pos.x - rect.min.x) / rect.width()).clamp(0.0, 1.0) * (db_max - db_min);
            if (pos.x - lo_x).abs() <= (pos.x - hi_x).abs() {
                params.lo_thresh_db = db.clamp(db_min, db_max);
                lo_changed = true;
            } else {
                params.hi_thresh_db = db.clamp(db_min, db_max);
                hi_changed = true;
            }
        }
    }

    (lo_changed, hi_changed)
}

fn draw_gr_history(painter: &Painter, rect: Rect, snap: &OpenDynamicsTelemetrySnapshot) {
    painter.rect_filled(rect, 2.0, COL_DISPLAY_BG);
    painter.rect_stroke(
        rect,
        2.0,
        Stroke::new(1.0, COL_CTRL_BORDER),
        egui::StrokeKind::Inside,
    );

    let mid_y = rect.center().y;
    painter.line_segment(
        [pos2(rect.min.x + 1.0, mid_y), pos2(rect.max.x - 1.0, mid_y)],
        Stroke::new(1.0, Color32::from_rgb(0x25, 0x29, 0x30)),
    );

    let n = DYN_DISPLAY_HISTORY;
    let pts: Vec<Pos2> = (0..n)
        .map(|i| {
            let idx = (snap.history_head + i) % n;
            let gr_db = snap.gr_history_db[idx].clamp(-30.0, 12.0);
            let x = rect.min.x + (i as f32 / (n - 1) as f32) * rect.width();
            // 0 dB en mid_y; -24 dB hacia abajo; +12 dB hacia arriba
            let y = (mid_y - (gr_db / 24.0) * (rect.height() * 0.45))
                .clamp(rect.min.y + 2.0, rect.max.y - 2.0);
            pos2(x, y)
        })
        .collect();
    painter.add(egui::Shape::line(pts, Stroke::new(1.35, COL_CYAN)));
}

fn draw_meters(
    painter: &Painter,
    rect: Rect,
    params: &OpenDynamicsParams,
    snap: &OpenDynamicsTelemetrySnapshot,
) {
    painter.rect_filled(rect, 2.0, Color32::from_rgb(0x1E, 0x20, 0x24));
    painter.rect_stroke(
        rect,
        2.0,
        Stroke::new(1.0, COL_CTRL_BORDER),
        egui::StrokeKind::Inside,
    );

    let inner = rect.shrink2(vec2(4.0, 6.0));
    let bar_w = 6.0;
    let in_rect = Rect::from_min_max(inner.min, pos2(inner.min.x + bar_w, inner.max.y));
    let out_rect = Rect::from_min_max(pos2(inner.max.x - bar_w, inner.min.y), inner.max);
    let gr_rect = Rect::from_min_max(
        pos2(inner.center().x - 3.0, inner.min.y),
        pos2(inner.center().x + 3.0, inner.max.y),
    );

    let db_to_y = |db: f32| -> f32 {
        let t = ((db - (-42.0)) / 42.0).clamp(0.0, 1.0);
        inner.max.y - t * inner.height()
    };

    // Fondos de barras
    painter.rect_filled(in_rect, 1.0, COL_DISPLAY_BG);
    painter.rect_filled(out_rect, 1.0, COL_DISPLAY_BG);
    painter.rect_filled(gr_rect, 1.0, COL_DISPLAY_BG);

    // Nivel Sidechain/Input
    let in_y = db_to_y(snap.sc_level_db);
    if in_y < in_rect.max.y - 0.5 {
        painter.rect_filled(
            Rect::from_min_max(pos2(in_rect.min.x, in_y), in_rect.max),
            1.0,
            COL_METER_GREEN,
        );
    }

    // Nivel Output
    let out_y = db_to_y(snap.out_level_db);
    if out_y < out_rect.max.y - 0.5 {
        painter.rect_filled(
            Rect::from_min_max(pos2(out_rect.min.x, out_y), out_rect.max),
            1.0,
            COL_METER_GREEN,
        );
    }

    // Barra central de Gain Reduction (0 dB en el centro o arriba)
    let gr = snap.gain_reduction_db;
    if gr.abs() > 0.1 {
        let zero_y = inner.min.y + 4.0;
        let gr_h = ((-gr).clamp(0.0, 36.0) / 36.0) * (inner.height() - 6.0);
        let fill = if gr < 0.0 {
            Rect::from_min_max(
                pos2(gr_rect.min.x, zero_y),
                pos2(gr_rect.max.x, (zero_y + gr_h).min(gr_rect.max.y)),
            )
        } else {
            let up_h = (gr.clamp(0.0, 24.0) / 24.0) * (inner.height() * 0.5);
            Rect::from_min_max(
                pos2(gr_rect.min.x, (inner.center().y - up_h).max(inner.min.y)),
                pos2(gr_rect.max.x, inner.center().y),
            )
        };
        painter.rect_filled(fill, 1.0, COL_CYAN);
    }

    // Marcas de escala (-10, -20, -30, -40) y ticks rojos de Lo/Hi Threshold
    for db in [-10.0_f32, -20.0, -30.0, -40.0] {
        let y = db_to_y(db);
        painter.text(
            pos2(inner.center().x, y),
            Align2::CENTER_CENTER,
            format!("{}", (-db) as i32),
            fonts::regular(7.5),
            Color32::from_rgb(0x78, 0x80, 0x8C),
        );
    }

    for th in [params.lo_thresh_db, params.hi_thresh_db] {
        let y = db_to_y(th);
        painter.line_segment(
            [pos2(in_rect.min.x - 2.0, y), pos2(in_rect.max.x + 3.0, y)],
            Stroke::new(1.5, COL_RED_TICK),
        );
    }
}

pub fn render_opendynamics_body(
    ui: &mut egui::Ui,
    app: &mut AppState,
    track_idx: usize,
    slot_idx: usize,
) {
    let Some(engine_track_idx) = track_idx.checked_sub(1) else {
        return;
    };

    let key = (track_idx, slot_idx);
    let mut state = ui_states()
        .lock()
        .ok()
        .and_then(|m| m.get(&key).cloned())
        .unwrap_or_default();

    // Sincronizar parámetros iniciales si es la primera vez que se dibuja el slot.
    let needs_initial_sync = synced_slots()
        .lock()
        .map(|mut s| s.insert(key))
        .unwrap_or(false);
    if needs_initial_sync {
        app.audio_proxy.send(crate::audio_proxy::GuiCommand::LoadNativeEffect {
            track_idx: engine_track_idx,
            slot_idx,
            name: "Hikaru OpenDynamics".to_string(),
        });
        push_all_params(app, engine_track_idx, slot_idx, &state.params);
    }

    // Leer telemetría lock-free del motor de audio.
    if let Some(telem) = telemetry_reg::lookup((engine_track_idx, slot_idx)) {
        state.last_snapshot = telem.snapshot();
        ui.ctx().request_repaint();
    }

    let full_rect = ui.available_rect_before_wrap();
    ui.painter().rect_filled(full_rect, 2.0, COL_PANEL_BG);

    let pad = 6.0;
    let meter_w = 54.0;
    let content_rect = full_rect.shrink(pad);
    let left_w = 136.0;
    let mid_x = content_rect.min.x + left_w + 6.0;
    let mid_w = (content_rect.max.x - meter_w - 6.0 - mid_x).max(90.0);

    // 1. Columna izquierda: Transfer Curve + Lo/Hi knobs + Sidechain selector
    let curve_rect = Rect::from_min_size(content_rect.min, vec2(left_w, 72.0));
    let (lo_drag, hi_drag) = draw_transfer_curve(ui, curve_rect, &mut state.params, &state.last_snapshot);
    if lo_drag {
        if let Some(v) = state.params.get_normalized(DYN_PARAM_LO_THRESH) {
            send_param(app, engine_track_idx, slot_idx, DYN_PARAM_LO_THRESH, v);
        }
    }
    if hi_drag {
        if let Some(v) = state.params.get_normalized(DYN_PARAM_HI_THRESH) {
            send_param(app, engine_track_idx, slot_idx, DYN_PARAM_HI_THRESH, v);
        }
    }

    // Knobs Lo y Hi debajo de la curva
    let knobs_top = curve_rect.max.y + 4.0;
    let knobs_rect = Rect::from_min_size(pos2(content_rect.min.x, knobs_top), vec2(left_w, 84.0));
    ui.allocate_ui_at_rect(knobs_rect, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(2.0, 2.0);
            // Grupo Low
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    let mut n = state.params.get_normalized(DYN_PARAM_LO_RATIO).unwrap_or(0.5);
                    if draw_bitwig_knob(
                        ui,
                        ("lo_ratio", track_idx, slot_idx),
                        &mut n,
                        0.5,
                        "Ratio",
                        format_ratio_label(state.params.lo_ratio),
                        11.0,
                        COL_ORANGE,
                        true,
                    ) {
                        state.params.set_normalized(DYN_PARAM_LO_RATIO, n);
                        send_param(app, engine_track_idx, slot_idx, DYN_PARAM_LO_RATIO, n);
                    }
                    let mut k = state.params.get_normalized(DYN_PARAM_LO_KNEE).unwrap_or(0.25);
                    if draw_bitwig_knob(
                        ui,
                        ("lo_knee", track_idx, slot_idx),
                        &mut k,
                        6.0 / DYN_MAX_KNEE_DB,
                        "Knee",
                        format!("{:.1} dB", state.params.lo_knee_db),
                        11.0,
                        COL_ORANGE,
                        false,
                    ) {
                        state.params.set_normalized(DYN_PARAM_LO_KNEE, k);
                        send_param(app, engine_track_idx, slot_idx, DYN_PARAM_LO_KNEE, k);
                    }
                });
                let mut th = state.params.get_normalized(DYN_PARAM_LO_THRESH).unwrap_or(0.5);
                if draw_bitwig_knob(
                    ui,
                    ("lo_th", track_idx, slot_idx),
                    &mut th,
                    (-30.0 - DYN_MIN_THRESH_DB) / (DYN_MAX_THRESH_DB - DYN_MIN_THRESH_DB),
                    "Lo Thresh",
                    format!("{:.1} dB", state.params.lo_thresh_db),
                    11.0,
                    COL_ORANGE,
                    false,
                ) {
                    state.params.set_normalized(DYN_PARAM_LO_THRESH, th);
                    send_param(app, engine_track_idx, slot_idx, DYN_PARAM_LO_THRESH, th);
                }
            });

            // Separador sutil
            ui.add_space(2.0);

            // Grupo High
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    let mut n = state.params.get_normalized(DYN_PARAM_HI_RATIO).unwrap_or(0.5);
                    if draw_bitwig_knob(
                        ui,
                        ("hi_ratio", track_idx, slot_idx),
                        &mut n,
                        0.5,
                        "Ratio",
                        format_ratio_label(state.params.hi_ratio),
                        11.0,
                        COL_ORANGE,
                        true,
                    ) {
                        state.params.set_normalized(DYN_PARAM_HI_RATIO, n);
                        send_param(app, engine_track_idx, slot_idx, DYN_PARAM_HI_RATIO, n);
                    }
                    let mut k = state.params.get_normalized(DYN_PARAM_HI_KNEE).unwrap_or(0.25);
                    if draw_bitwig_knob(
                        ui,
                        ("hi_knee", track_idx, slot_idx),
                        &mut k,
                        6.0 / DYN_MAX_KNEE_DB,
                        "Knee",
                        format!("{:.1} dB", state.params.hi_knee_db),
                        11.0,
                        COL_ORANGE,
                        false,
                    ) {
                        state.params.set_normalized(DYN_PARAM_HI_KNEE, k);
                        send_param(app, engine_track_idx, slot_idx, DYN_PARAM_HI_KNEE, k);
                    }
                });
                let mut th = state.params.get_normalized(DYN_PARAM_HI_THRESH).unwrap_or(0.83);
                if draw_bitwig_knob(
                    ui,
                    ("hi_th", track_idx, slot_idx),
                    &mut th,
                    (-10.0 - DYN_MIN_THRESH_DB) / (DYN_MAX_THRESH_DB - DYN_MIN_THRESH_DB),
                    "Hi Thresh",
                    format!("{:.1} dB", state.params.hi_thresh_db),
                    11.0,
                    COL_ORANGE,
                    false,
                ) {
                    state.params.set_normalized(DYN_PARAM_HI_THRESH, th);
                    send_param(app, engine_track_idx, slot_idx, DYN_PARAM_HI_THRESH, th);
                }
            });
        });
    });

    // Selector de Sidechain abajo a la izquierda
    let sc_row_y = content_rect.max.y - 20.0;
    let sc_drop_rect = Rect::from_min_size(pos2(content_rect.min.x, sc_row_y), vec2(left_w, 19.0));
    let sc_label = match state.params.sc_source {
        SidechainSource::DeviceInput => "× Device Input".to_string(),
        SidechainSource::Track {
            track_idx: src_eng_t,
            post_fx,
        } => {
            let gui_t_idx = src_eng_t + 1;
            let t_name = app
                .current_tracks()
                .get(gui_t_idx)
                .map(|t| t.name.clone())
                .unwrap_or_else(|| format!("Track {}", src_eng_t + 1));
            let tag = if post_fx { "POST" } else { "PRE" };
            format!("{t_name} ({tag})")
        }
    };

    let sc_btn_resp = ui.allocate_rect(sc_drop_rect, Sense::click());
    let sc_bg = if sc_btn_resp.hovered() {
        Color32::from_rgb(0x49, 0x4C, 0x54)
    } else {
        COL_CTRL_BG
    };
    ui.painter().rect_filled(sc_drop_rect, 2.0, sc_bg);
    ui.painter().rect_stroke(
        sc_drop_rect,
        2.0,
        Stroke::new(1.0, COL_CTRL_BORDER),
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        pos2(sc_drop_rect.min.x + 6.0, sc_drop_rect.center().y),
        Align2::LEFT_CENTER,
        &sc_label,
        fonts::regular(9.5),
        Color32::from_rgb(0xEC, 0xEE, 0xF2),
    );
    ui.painter().text(
        pos2(sc_drop_rect.max.x - 7.0, sc_drop_rect.center().y),
        Align2::RIGHT_CENTER,
        "▾",
        fonts::regular(9.5),
        COL_TEXT_DIM,
    );

    let popup_id = ui.make_persistent_id(("dyn_sc_popup", track_idx, slot_idx));
    if sc_btn_resp.clicked() {
        ui.memory_mut(|mem| mem.toggle_popup(popup_id));
    }
    let track_names: Vec<(usize, String)> = app
        .current_tracks()
        .iter()
        .enumerate()
        .filter_map(|(i, t)| {
            let eng = i.checked_sub(1)?;
            if eng < 16 {
                Some((eng, t.name.clone()))
            } else {
                None
            }
        })
        .collect();

    egui::popup_below_widget(
        ui,
        popup_id,
        &sc_btn_resp,
        egui::PopupCloseBehavior::CloseOnClick,
        |ui| {
            ui.set_min_width(150.0);
            if ui
                .selectable_label(
                    state.params.sc_source == SidechainSource::DeviceInput,
                    "× Device Input",
                )
                .clicked()
            {
                state.params.sc_source = SidechainSource::DeviceInput;
                send_param(
                    app,
                    engine_track_idx,
                    slot_idx,
                    DYN_PARAM_SC_SOURCE,
                    state.params.sc_source.to_norm(),
                );
            }
            ui.separator();
            ui.label(
                egui::RichText::new("TRACKS")
                    .font(fonts::semibold(9.0))
                    .color(COL_TEXT_DIM),
            );
            for (eng_t, name) in &track_names {
                ui.menu_button(name, |ui| {
                    let pre_src = SidechainSource::Track {
                        track_idx: *eng_t,
                        post_fx: false,
                    };
                    let post_src = SidechainSource::Track {
                        track_idx: *eng_t,
                        post_fx: true,
                    };
                    if ui
                        .selectable_label(
                            state.params.sc_source == pre_src,
                            format!("{name} (PRE)"),
                        )
                        .clicked()
                    {
                        state.params.sc_source = pre_src;
                        send_param(
                            app,
                            engine_track_idx,
                            slot_idx,
                            DYN_PARAM_SC_SOURCE,
                            pre_src.to_norm(),
                        );
                        ui.close_menu();
                    }
                    if ui
                        .selectable_label(
                            state.params.sc_source == post_src,
                            format!("{name} (POST)"),
                        )
                        .clicked()
                    {
                        state.params.sc_source = post_src;
                        send_param(
                            app,
                            engine_track_idx,
                            slot_idx,
                            DYN_PARAM_SC_SOURCE,
                            post_src.to_norm(),
                        );
                        ui.close_menu();
                    }
                });
            }
        },
    );

    // 2. Columna central-derecha: Osciloscopio GR + Peak/RMS + Attack/Release/Output + SC Gain / Sc FX
    let hist_rect = Rect::from_min_size(pos2(mid_x, content_rect.min.y), vec2(mid_w, 56.0));
    draw_gr_history(ui.painter(), hist_rect, &state.last_snapshot);

    // Botones Peak / RMS
    let mode_y = hist_rect.max.y + 5.0;
    let half_w = (mid_w - 4.0) * 0.5;
    let peak_rect = Rect::from_min_size(pos2(mid_x, mode_y), vec2(half_w, 18.0));
    let rms_rect = Rect::from_min_size(pos2(mid_x + half_w + 4.0, mode_y), vec2(half_w, 18.0));

    let is_rms = state.params.detector_mode == DetectorMode::Rms;
    for (r, label, active, mode_val) in [
        (peak_rect, "Peak", !is_rms, DetectorMode::Peak),
        (rms_rect, "RMS", is_rms, DetectorMode::Rms),
    ] {
        let resp = ui.allocate_rect(r, Sense::click());
        let bg = if active {
            COL_ORANGE
        } else if resp.hovered() {
            Color32::from_rgb(0x49, 0x4C, 0x54)
        } else {
            COL_CTRL_BG
        };
        let fg = if active {
            Color32::from_rgb(0x16, 0x17, 0x1A)
        } else {
            Color32::WHITE
        };
        ui.painter().rect_filled(r, 2.0, bg);
        ui.painter().rect_stroke(
            r,
            2.0,
            Stroke::new(1.0, COL_CTRL_BORDER),
            egui::StrokeKind::Inside,
        );
        ui.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            label,
            fonts::semibold(9.5),
            fg,
        );
        if resp.clicked() {
            state.params.detector_mode = mode_val;
            send_param(
                app,
                engine_track_idx,
                slot_idx,
                DYN_PARAM_DETECTOR_MODE,
                mode_val.to_norm(),
            );
        }
    }

    // Knobs Attack / Release / Output
    let env_rect = Rect::from_min_size(pos2(mid_x, mode_y + 22.0), vec2(mid_w, 54.0));
    ui.allocate_ui_at_rect(env_rect, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(3.0, 2.0);
            let mut att = state.params.get_normalized(DYN_PARAM_ATTACK_MS).unwrap_or(0.5);
            let def_att = ((10.0_f32 / DYN_MIN_ATTACK_MS).ln()
                / (DYN_MAX_ATTACK_MS / DYN_MIN_ATTACK_MS).ln())
                .clamp(0.0, 1.0);
            if draw_bitwig_knob(
                ui,
                ("att", track_idx, slot_idx),
                &mut att,
                def_att,
                "Attack",
                format!("{:.1} ms", state.params.attack_ms),
                12.0,
                COL_ORANGE,
                false,
            ) {
                state.params.set_normalized(DYN_PARAM_ATTACK_MS, att);
                send_param(app, engine_track_idx, slot_idx, DYN_PARAM_ATTACK_MS, att);
            }

            let mut rel = state.params.get_normalized(DYN_PARAM_RELEASE_MS).unwrap_or(0.5);
            let def_rel = ((100.0_f32 / DYN_MIN_RELEASE_MS).ln()
                / (DYN_MAX_RELEASE_MS / DYN_MIN_RELEASE_MS).ln())
                .clamp(0.0, 1.0);
            if draw_bitwig_knob(
                ui,
                ("rel", track_idx, slot_idx),
                &mut rel,
                def_rel,
                "Release",
                format!("{:.0} ms", state.params.release_ms),
                12.0,
                COL_ORANGE,
                false,
            ) {
                state.params.set_normalized(DYN_PARAM_RELEASE_MS, rel);
                send_param(app, engine_track_idx, slot_idx, DYN_PARAM_RELEASE_MS, rel);
            }

            let mut out = state.params.get_normalized(DYN_PARAM_OUTPUT_DB).unwrap_or(0.5);
            if draw_bitwig_knob(
                ui,
                ("out", track_idx, slot_idx),
                &mut out,
                0.5,
                "Output",
                format!("{:+.1} dB", state.params.output_db),
                12.0,
                COL_ORANGE,
                true,
            ) {
                state.params.set_normalized(DYN_PARAM_OUTPUT_DB, out);
                send_param(app, engine_track_idx, slot_idx, DYN_PARAM_OUTPUT_DB, out);
            }
        });
    });

    // Fila inferior: Sidechain Gain (draggable) + botón Sc FX
    let sc_gain_w = (mid_w - 42.0).max(46.0);
    let sc_gain_rect = Rect::from_min_size(pos2(mid_x, sc_row_y), vec2(sc_gain_w, 19.0));
    let sc_fx_rect = Rect::from_min_size(pos2(sc_gain_rect.max.x + 4.0, sc_row_y), vec2(38.0, 19.0));

    let gain_resp = ui.allocate_rect(sc_gain_rect, Sense::click_and_drag());
    if gain_resp.double_clicked() {
        state.params.sc_gain_db = 0.0;
        send_param(app, engine_track_idx, slot_idx, DYN_PARAM_SC_GAIN_DB, 0.5);
    } else if gain_resp.dragged() {
        let sens = if ui.input(|i| i.modifiers.shift) { 0.05 } else { 0.2 };
        let delta = -gain_resp.drag_delta().y * sens;
        if delta.abs() > 1e-4 {
            state.params.sc_gain_db =
                (state.params.sc_gain_db + delta).clamp(DYN_MIN_GAIN_DB, DYN_MAX_GAIN_DB);
            if let Some(n) = state.params.get_normalized(DYN_PARAM_SC_GAIN_DB) {
                send_param(app, engine_track_idx, slot_idx, DYN_PARAM_SC_GAIN_DB, n);
            }
        }
    }
    if gain_resp.hovered() || gain_resp.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::ResizeVertical);
        gain_resp.clone().on_hover_text("Sidechain Gain (drag vertical, double-click reset)");
    }
    ui.painter().rect_filled(sc_gain_rect, 2.0, COL_DISPLAY_BG);
    ui.painter().rect_stroke(
        sc_gain_rect,
        2.0,
        Stroke::new(1.0, COL_CTRL_BORDER),
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        sc_gain_rect.center(),
        Align2::CENTER_CENTER,
        format!("{:.1} dB", state.params.sc_gain_db),
        fonts::semibold(9.5),
        COL_ORANGE,
    );

    let sc_fx_resp = ui.allocate_rect(sc_fx_rect, Sense::click());
    let sc_fx_bg = if state.sc_fx_open {
        Color32::from_rgb(0x3D, 0x8F, 0xB8)
    } else if sc_fx_resp.hovered() {
        Color32::from_rgb(0x49, 0x4C, 0x54)
    } else {
        COL_CTRL_BG
    };
    ui.painter().rect_filled(sc_fx_rect, 2.0, sc_fx_bg);
    ui.painter().rect_stroke(
        sc_fx_rect,
        2.0,
        Stroke::new(1.0, COL_CTRL_BORDER),
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        sc_fx_rect.center(),
        Align2::CENTER_CENTER,
        "Sc FX",
        fonts::semibold(9.0),
        Color32::WHITE,
    );
    if sc_fx_resp.clicked() {
        state.sc_fx_open = !state.sc_fx_open;
    }

    // 3. Columna derecha: Medidores Input/SC, GR, Output
    let meters_rect = Rect::from_min_max(
        pos2(content_rect.max.x - meter_w, content_rect.min.y),
        content_rect.max,
    );
    draw_meters(ui.painter(), meters_rect, &state.params, &state.last_snapshot);

    if let Ok(mut m) = ui_states().lock() {
        m.insert(key, state);
    }
    let _ = CornerRadius::same(2);
}
