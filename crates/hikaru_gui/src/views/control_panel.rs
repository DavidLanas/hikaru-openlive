// Hikaru OpenLive - Control Panel / Dashboard (Bitwig-inspired egui)
// GNU AGPLv3
// crates/hikaru_gui/src/views/control_panel.rs

use std::path::{Path, PathBuf};

use egui::{
    pos2, vec2, Align, Align2, Area, Color32, Context, CornerRadius, CursorIcon, Frame, Id, Key,
    Layout, Margin, Order, Rect, RichText, ScrollArea, Sense, Shadow, Stroke, StrokeKind,
    TextEdit, Ui, UiBuilder, Window,
};

use crate::app::{AppMode, AppState, OpenLiveView, OpenStudioView};
use crate::project;
use crate::theme::*;
use crate::version::VERSION;
use crate::views::audio_settings::AudioBackend;
use crate::views::branding::energy_core_logo_widget;
use crate::views::menu_bar;

// =========================================================================
// PALETA BITWIG DASHBOARD
// =========================================================================

const DASH_BG: Color32 = hex(0x2B2B2B);
const DASH_TOPBAR_BG: Color32 = hex(0x2E2E2E);
const DASH_BORDER: Color32 = hex(0x3F3F3F);
const DASH_DIVIDER: Color32 = hex(0x212121);
const DASH_SECTION_LINE: Color32 = hex(0x383838);
const DASH_SEARCH_BG: Color32 = hex(0x1B1B1B);
const DASH_SEARCH_BORDER: Color32 = hex(0x383838);
const DASH_BTN_BG: Color32 = hex(0x3A3A3A);
const DASH_BTN_HOVER: Color32 = hex(0x474747);
const DASH_BTN_BORDER: Color32 = hex(0x4D4D4D);
const DASH_ROW_HOVER: Color32 = hex(0x333333);
const DASH_ORANGE: Color32 = hex(0xEC7414);
const DASH_LIST_BG: Color32 = hex(0x1E1E1E);
const DASH_PILL_BG: Color32 = hex(0xE0E0E0);
const DASH_PILL_TEXT: Color32 = hex(0x1C1C1C);

// =========================================================================
// NAVEGACIÓN DEL DASHBOARD
// =========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DashboardTopTab {
    User,
    Settings,
    Plugins,
    Help,
}

impl Default for DashboardTopTab {
    fn default() -> Self {
        Self::User
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DashboardSubTab {
    // USER
    QuickStart,
    RecentProjects,
    MyProjects,
    MyTemplates,
    // SETTINGS (Bitwig-aligned + Hikaru MCP)
    Interface,
    Behavior,
    Audio,
    Recording,
    Controllers,
    Synchronization,
    Locations,
    ExternalPlugins,
    McpServers,
    // PLUGINS
    VstClap,
    NativeDevices,
    // HELP / SETTINGS
    About,
    Shortcuts,
}

impl Default for DashboardSubTab {
    fn default() -> Self {
        Self::RecentProjects
    }
}

pub struct BitwigSettingsState {
    // User Interface
    pub language_idx: usize,
    pub display_profile_idx: usize,
    pub ui_scaling_percent: u32,
    pub ui_scaling_auto: bool,
    pub contrast_midtones: f32,
    pub contrast_black_level: f32,
    pub contrast_grid_lines: f32,
    pub meter_mode_idx: usize,
    pub waveform_display_idx: usize,
    pub playhead_follow_idx: usize,
    pub middle_mouse_nav_idx: usize,
    pub absolute_mouse_mode: bool,
    pub reverse_zoom_direction: bool,
    pub show_loop_region: bool,
    // Behavior
    pub notify_early_access: bool,
    pub open_on_start_idx: usize,
    pub use_template_new_project: bool,
    pub stretch_behavior_idx: usize,
    pub tempo_analysis_idx: usize,
    pub start_clip_from_idx: usize,
    pub new_track_volume_db: f32,
    pub import_stretch_mode_idx: usize,
    pub record_stretch_mode_idx: usize,
    pub default_fade_ms: f32,
    pub auto_create_fades: bool,
    pub sequencer_latency_ms: u32,
    pub floating_windows_follow_track: bool,
    pub exclusive_solo: bool,
    pub select_track_arranger: bool,
    pub select_track_launcher: bool,
    pub set_play_start_arranger: bool,
    pub note_chase: bool,
    // Audio
    pub block_size_auto: bool,
    pub recording_offset_samples: i32,
    // Recording
    pub start_transport_on_record: bool,
    pub write_automation_on_record: bool,
    pub audio_latency_compensation: bool,
    pub auto_arm_instrument: bool,
    pub auto_arm_audio: bool,
    pub pre_roll_idx: usize,
    pub metronome_during_preroll: bool,
    pub record_quantization_idx: usize,
    pub quantize_note_length: bool,
    pub recording_resolution_idx: usize,
    pub bounce_resolution_idx: usize,
    // Controllers
    pub takeover_mode_idx: usize,
    pub configured_controllers: Vec<String>,
    // Synchronization
    pub sync_method_idx: usize,
    pub midi_clock_input_idx: usize,
    pub ableton_link_start_stop: bool,
    pub ableton_link_offset_ms: i32,
    pub mtc_rate_idx: usize,
    // Locations
    pub projects_path: String,
    pub library_path: String,
    pub packages_path: String,
    pub sound_locations: Vec<String>,
    pub controller_scripts_path: String,
    pub audio_cache_path: String,
    pub browser_plugins_mode_idx: usize,
    pub prefer_clap: bool,
    pub prefer_vst3: bool,
    pub prefer_64bit: bool,
    // Plug-ins
    pub plugin_hosting_mode_idx: usize,
    pub plugin_override_search: String,
    pub plugin_overrides: Vec<String>,
    pub show_plugin_errors_modal: bool,
    // Shortcuts
    pub shortcuts_target_idx: usize,
    pub shortcuts_mapping_idx: usize,
    pub shortcuts_action_filter: String,
    pub shortcuts_key_filter: String,
    pub shortcuts_expanded_cats: Vec<String>,
    pub map_capslock_note_input: bool,
}

impl Default for BitwigSettingsState {
    fn default() -> Self {
        Self {
            language_idx: 0,
            display_profile_idx: 0,
            ui_scaling_percent: 100,
            ui_scaling_auto: true,
            contrast_midtones: 50.0,
            contrast_black_level: 33.0,
            contrast_grid_lines: 50.0,
            meter_mode_idx: 0,
            waveform_display_idx: 1,
            playhead_follow_idx: 0,
            middle_mouse_nav_idx: 1,
            absolute_mouse_mode: false,
            reverse_zoom_direction: false,
            show_loop_region: true,
            notify_early_access: false,
            open_on_start_idx: 0,
            use_template_new_project: false,
            stretch_behavior_idx: 0,
            tempo_analysis_idx: 0,
            start_clip_from_idx: 0,
            new_track_volume_db: -10.0,
            import_stretch_mode_idx: 0,
            record_stretch_mode_idx: 1,
            default_fade_ms: 10.0,
            auto_create_fades: true,
            sequencer_latency_ms: 50,
            floating_windows_follow_track: false,
            exclusive_solo: false,
            select_track_arranger: false,
            select_track_launcher: false,
            set_play_start_arranger: true,
            note_chase: false,
            block_size_auto: true,
            recording_offset_samples: 0,
            start_transport_on_record: false,
            write_automation_on_record: true,
            audio_latency_compensation: true,
            auto_arm_instrument: true,
            auto_arm_audio: false,
            pre_roll_idx: 0,
            metronome_during_preroll: true,
            record_quantization_idx: 0,
            quantize_note_length: true,
            recording_resolution_idx: 1,
            bounce_resolution_idx: 1,
            takeover_mode_idx: 2,
            configured_controllers: Vec::new(),
            sync_method_idx: 0,
            midi_clock_input_idx: 0,
            ableton_link_start_stop: true,
            ableton_link_offset_ms: 0,
            mtc_rate_idx: 0,
            projects_path: "~/Hikaru Studio/Projects".to_string(),
            library_path: "~/Hikaru Studio/Library".to_string(),
            packages_path: "~/.HikaruStudio/installed-packages".to_string(),
            sound_locations: vec!["~/Music/Samples".to_string()],
            controller_scripts_path: "~/Hikaru Studio/Controller Scripts".to_string(),
            audio_cache_path: "~/.HikaruStudio/cache/audio".to_string(),
            browser_plugins_mode_idx: 1,
            prefer_clap: true,
            prefer_vst3: true,
            prefer_64bit: true,
            plugin_hosting_mode_idx: 0,
            plugin_override_search: String::new(),
            plugin_overrides: Vec::new(),
            show_plugin_errors_modal: false,
            shortcuts_target_idx: 0,
            shortcuts_mapping_idx: 0,
            shortcuts_action_filter: String::new(),
            shortcuts_key_filter: String::new(),
            shortcuts_expanded_cats: vec!["File".to_string(), "General".to_string()],
            map_capslock_note_input: true,
        }
    }
}

pub struct ControlPanelState {
    pub is_open: bool,
    pub top_tab: DashboardTopTab,
    pub sub_tab: DashboardSubTab,
    pub search_query: String,
    pub recent_projects: Vec<PathBuf>,
    pub status_notice: Option<String>,
    pub settings: BitwigSettingsState,
}

impl Default for ControlPanelState {
    fn default() -> Self {
        Self {
            is_open: false,
            top_tab: DashboardTopTab::User,
            sub_tab: DashboardSubTab::RecentProjects,
            search_query: String::new(),
            recent_projects: discover_workspace_projects(),
            status_notice: None,
            settings: BitwigSettingsState::default(),
        }
    }
}

impl ControlPanelState {
    pub fn open_mcp_servers(&mut self) {
        self.is_open = true;
        self.top_tab = DashboardTopTab::Settings;
        self.sub_tab = DashboardSubTab::McpServers;
    }

    pub fn record_recent(&mut self, path: &Path) {
        let p = path.to_path_buf();
        self.recent_projects.retain(|existing| existing != &p);
        self.recent_projects.insert(0, p);
        if self.recent_projects.len() > 24 {
            self.recent_projects.truncate(24);
        }
    }

    fn select_top_tab(&mut self, tab: DashboardTopTab) {
        self.top_tab = tab;
        self.sub_tab = match tab {
            DashboardTopTab::User => DashboardSubTab::RecentProjects,
            DashboardTopTab::Settings => DashboardSubTab::Interface,
            DashboardTopTab::Plugins => DashboardSubTab::VstClap,
            DashboardTopTab::Help => DashboardSubTab::About,
        };
    }
}

fn discover_workspace_projects() -> Vec<PathBuf> {
    let mut found = Vec::new();
    if let Ok(entries) = std::fs::read_dir(".") {
        for entry in entries.flatten() {
            let path = entry.path();
            if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                if ext == project::OPENLIVE_EXTENSION
                    || ext == project::OPENSTUDIO_EXTENSION
                    || ext.eq_ignore_ascii_case(project::DAWPROJECT_EXTENSION)
                    || ext.eq_ignore_ascii_case(project::BWPROJECT_EXTENSION)
                {
                    found.push(path);
                }
            }
        }
    }
    found
}

// =========================================================================
// RENDER PRINCIPAL
// =========================================================================

pub fn render(ctx: &Context, state: &mut AppState) {
    if !state.control_panel_state.is_open {
        return;
    }

    // Cerrar con Escape
    if ctx.input(|i| i.key_pressed(Key::Escape)) {
        state.control_panel_state.is_open = false;
        return;
    }

    // Backdrop oscuro translúcido estilo Bitwig
    let screen_rect = ctx.screen_rect();
    Area::new(Id::new("hikaru_dashboard_backdrop"))
        .order(Order::Middle)
        .fixed_pos(screen_rect.min)
        .show(ctx, |ui| {
            let resp = ui.allocate_rect(screen_rect, Sense::click());
            ui.painter().rect_filled(
                screen_rect,
                0.0,
                Color32::from_black_alpha(135),
            );
            if resp.clicked() {
                state.control_panel_state.is_open = false;
            }
        });

    let mut is_open = state.control_panel_state.is_open;
    let frame = Frame::NONE
        .fill(DASH_BG)
        .stroke(Stroke::new(1.0_f32, DASH_BORDER))
        .corner_radius(CornerRadius::same(6))
        .shadow(Shadow {
            offset: [0, 10],
            blur: 28,
            spread: 2,
            color: Color32::from_black_alpha(160),
        })
        .inner_margin(Margin::ZERO);

    Window::new("hikaru_dashboard_window")
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .order(Order::Foreground)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .fixed_size([860.0, 580.0])
        .frame(frame)
        .show(ctx, |ui| {
            ui.set_min_size(vec2(860.0, 580.0));
            ui.set_max_size(vec2(860.0, 580.0));

            // 1. Barra superior estilo Bitwig (USER | SETTINGS | PLUGINS | HELP | ×)
            render_top_bar(ui, state, &mut is_open);

            // Línea divisoria sutil bajo la barra superior
            let sep_rect = ui.available_rect_before_wrap();
            let line_y = sep_rect.min.y;
            ui.painter().line_segment(
                [pos2(sep_rect.min.x, line_y), pos2(sep_rect.max.x, line_y)],
                Stroke::new(1.0_f32, DASH_DIVIDER),
            );

            // 2. Cuerpo de 2 columnas: Sidebar izquierdo + Contenido derecho
            let body_rect = ui.available_rect_before_wrap();
            let sidebar_w = 186.0;
            let sidebar_rect = Rect::from_min_max(
                body_rect.min,
                pos2(body_rect.min.x + sidebar_w, body_rect.max.y),
            );
            let content_rect = Rect::from_min_max(
                pos2(body_rect.min.x + sidebar_w, body_rect.min.y),
                body_rect.max,
            );

            ui.allocate_new_ui(UiBuilder::new().max_rect(sidebar_rect), |ui| {
                render_sidebar(ui, state, &mut is_open, sidebar_rect);
            });
            ui.allocate_new_ui(UiBuilder::new().max_rect(content_rect), |ui| {
                render_main_content(ui, state, &mut is_open, content_rect);
            });
        });

    state.control_panel_state.is_open = is_open;
}

// =========================================================================
// TOP BAR (BITWIG STYLE)
// =========================================================================

fn render_top_bar(ui: &mut Ui, state: &mut AppState, is_open: &mut bool) {
    let top_h = 54.0;
    let (top_rect, _) = ui.allocate_exact_size(vec2(860.0, top_h), Sense::hover());

    ui.painter().rect_filled(
        top_rect,
        CornerRadius {
            nw: 6,
            ne: 6,
            sw: 0,
            se: 0,
        },
        DASH_TOPBAR_BG,
    );

    let tabs = [
        ("USER", DashboardTopTab::User),
        ("SETTINGS", DashboardTopTab::Settings),
        ("PLUGINS", DashboardTopTab::Plugins),
        ("HELP", DashboardTopTab::Help),
    ];

    let mut x = top_rect.min.x + 24.0;
    let center_y = top_rect.center().y;

    for (label, tab) in tabs {
        let active = state.control_panel_state.top_tab == tab;
        let galley = ui.painter().layout_no_wrap(
            label.to_string(),
            egui::FontId::proportional(17.5),
            Color32::WHITE,
        );
        let text_w = galley.size().x;
        let tab_rect = Rect::from_min_size(
            pos2(x, top_rect.min.y + 8.0),
            vec2(text_w + 16.0, top_h - 16.0),
        );
        let resp = ui.interact(tab_rect, ui.id().with(("dash_top", label)), Sense::click());

        let color = if active {
            Color32::WHITE
        } else if resp.hovered() {
            Color32::from_rgb(0xD2, 0xD2, 0xD2)
        } else {
            Color32::from_rgb(0x8E, 0x8E, 0x8E)
        };

        ui.painter().text(
            pos2(tab_rect.min.x + 4.0, center_y),
            Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(17.5),
            color,
        );

        if active {
            let line_y = top_rect.max.y - 2.0;
            ui.painter().line_segment(
                [pos2(tab_rect.min.x + 4.0, line_y), pos2(tab_rect.min.x + 4.0 + text_w, line_y)],
                Stroke::new(2.5_f32, DASH_ORANGE),
            );
        }

        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if resp.clicked() {
            state.control_panel_state.select_top_tab(tab);
        }

        // Espaciado generoso estilo Bitwig entre las pestañas superiores
        x += text_w + 68.0;
    }

    // Botón cerrar (×) minimalista a la derecha
    let close_size = 28.0;
    let close_rect = Rect::from_center_size(
        pos2(top_rect.max.x - 26.0, center_y),
        vec2(close_size, close_size),
    );
    let close_resp = ui.interact(close_rect, ui.id().with("dash_close_x"), Sense::click());
    let x_col = if close_resp.hovered() {
        Color32::WHITE
    } else {
        Color32::from_rgb(0x9A, 0x9A, 0x9A)
    };
    let r = 5.5_f32;
    let c = close_rect.center();
    ui.painter().line_segment(
        [pos2(c.x - r, c.y - r), pos2(c.x + r, c.y + r)],
        Stroke::new(1.3_f32, x_col),
    );
    ui.painter().line_segment(
        [pos2(c.x + r, c.y - r), pos2(c.x - r, c.y + r)],
        Stroke::new(1.3_f32, x_col),
    );
    if close_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if close_resp.clicked() {
        *is_open = false;
    }
}

// =========================================================================
// SIDEBAR IZQUIERDO
// =========================================================================

fn render_sidebar(
    ui: &mut Ui,
    state: &mut AppState,
    is_open: &mut bool,
    side_rect: Rect,
) {
    let width = side_rect.width();
    let height = side_rect.height();
    let items: &[(&str, DashboardSubTab)] = match state.control_panel_state.top_tab {
        DashboardTopTab::User => &[
            ("Quick Start", DashboardSubTab::QuickStart),
            ("Recent Projects", DashboardSubTab::RecentProjects),
            ("My Projects", DashboardSubTab::MyProjects),
            ("My Templates", DashboardSubTab::MyTemplates),
        ],
        DashboardTopTab::Settings => &[
            ("User Interface", DashboardSubTab::Interface),
            ("Behavior", DashboardSubTab::Behavior),
            ("Audio", DashboardSubTab::Audio),
            ("Recording", DashboardSubTab::Recording),
            ("Controllers", DashboardSubTab::Controllers),
            ("Synchronization", DashboardSubTab::Synchronization),
            ("Locations", DashboardSubTab::Locations),
            ("Plug-ins", DashboardSubTab::ExternalPlugins),
            ("Shortcuts", DashboardSubTab::Shortcuts),
            ("MCP Servers", DashboardSubTab::McpServers),
        ],
        DashboardTopTab::Plugins => &[
            ("VST3 / CLAP", DashboardSubTab::VstClap),
            ("Native Devices", DashboardSubTab::NativeDevices),
        ],
        DashboardTopTab::Help => &[
            ("About Hikaru", DashboardSubTab::About),
            ("Shortcuts", DashboardSubTab::Shortcuts),
        ],
    };

    let pad_x = 22.0;

    // Lista superior de sub-pestañas con indicador naranja vertical a la izquierda
    let mut y = side_rect.min.y + 20.0;
    for &(label, sub) in items {
        let active = state.control_panel_state.sub_tab == sub;
        let row_rect = Rect::from_min_size(pos2(side_rect.min.x + pad_x, y), vec2(width - pad_x * 2.0, 24.0));
        let resp = ui.interact(row_rect, ui.id().with(("dash_sub", label)), Sense::click());

        if active {
            // Barra vertical naranja Bitwig (2.5px)
            let bar_rect = Rect::from_min_size(
                pos2(row_rect.min.x, row_rect.min.y + 3.5),
                vec2(2.5, row_rect.height() - 7.0),
            );
            ui.painter().rect_filled(bar_rect, 1.0, DASH_ORANGE);
        }

        let text_col = if active {
            Color32::WHITE
        } else if resp.hovered() {
            Color32::from_rgb(0xD8, 0xD8, 0xD8)
        } else {
            Color32::from_rgb(0x96, 0x96, 0x96)
        };

        ui.painter().text(
            pos2(row_rect.min.x + 10.0, row_rect.center().y),
            Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(12.0),
            text_col,
        );

        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if resp.clicked() {
            state.control_panel_state.sub_tab = sub;
        }

        y += 28.0;
    }

    // Botones de acción apilados abajo (solo en USER, estilo Bitwig)
    if state.control_panel_state.top_tab == DashboardTopTab::User {
        let btn_w = width - pad_x * 2.0;
        let btn_h = 26.0;
        let btn_gap = 7.0;
        let bottom_pad = 24.0;
        let start_y = side_rect.min.y + height - bottom_pad - (btn_h * 4.0 + btn_gap * 3.0);

        let actions = [
            ("New Project...", 0),
            ("Open File...", 1),
            ("Save Project...", 2),
            ("Audio Setup...", 3),
        ];

        for (idx, (label, action_id)) in actions.iter().enumerate() {
            let by = start_y + idx as f32 * (btn_h + btn_gap);
            let rect = Rect::from_min_size(pos2(side_rect.min.x + pad_x, by), vec2(btn_w, btn_h));
            if paint_bitwig_button(ui, rect, label, ("dash_side_btn", *action_id)) {
                match action_id {
                    0 => {
                        menu_bar::new_project(state);
                        *is_open = false;
                    }
                    1 => {
                        menu_bar::open_project(state);
                        if let Some(p) = state.project_path.clone() {
                            state.control_panel_state.record_recent(&p);
                        }
                        *is_open = false;
                    }
                    2 => {
                        menu_bar::save_project(state, false);
                        if let Some(p) = state.project_path.clone() {
                            state.control_panel_state.record_recent(&p);
                        }
                    }
                    3 => {
                        state.control_panel_state.top_tab = DashboardTopTab::Settings;
                        state.control_panel_state.sub_tab = DashboardSubTab::Audio;
                    }
                    _ => {}
                }
            }
        }
    }
}

// =========================================================================
// CONTENIDO PRINCIPAL DERECHO
// =========================================================================

fn render_main_content(
    ui: &mut Ui,
    state: &mut AppState,
    is_open: &mut bool,
    content_rect: Rect,
) {
    let width = content_rect.width();
    let height = content_rect.height();
    let pad_left = 10.0;
    let pad_right = 26.0;
    let pad_top = 20.0;
    let inner_rect = Rect::from_min_max(
        pos2(content_rect.min.x + pad_left, content_rect.min.y + pad_top),
        pos2(content_rect.min.x + width - pad_right, content_rect.min.y + height - 20.0),
    );

    ui.allocate_new_ui(UiBuilder::new().max_rect(inner_rect), |ui| {
        ui.set_width(inner_rect.width());

        let show_search = matches!(
            state.control_panel_state.sub_tab,
            DashboardSubTab::RecentProjects
                | DashboardSubTab::MyProjects
                | DashboardSubTab::MyTemplates
                | DashboardSubTab::VstClap
                | DashboardSubTab::NativeDevices
        );

        if show_search {
            render_search_bar(ui, &mut state.control_panel_state.search_query, inner_rect.width());
            ui.add_space(14.0);
        }

        ScrollArea::vertical()
            .id_salt(("dash_content_scroll", state.control_panel_state.sub_tab as u8))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(inner_rect.width());
                match state.control_panel_state.sub_tab {
                    DashboardSubTab::RecentProjects => render_recent_projects(ui, state, is_open),
                    DashboardSubTab::QuickStart => render_quick_start(ui, state, is_open),
                    DashboardSubTab::MyProjects => render_my_projects(ui, state, is_open),
                    DashboardSubTab::MyTemplates => render_templates(ui, state, is_open),
                    DashboardSubTab::Interface => render_interface_tab(ui, state),
                    DashboardSubTab::Behavior => render_behavior_tab(ui, state),
                    DashboardSubTab::Audio => render_audio_settings(ui, state),
                    DashboardSubTab::Recording => render_recording_tab(ui, state),
                    DashboardSubTab::Controllers => render_controllers_tab(ui, state),
                    DashboardSubTab::Synchronization => render_synchronization_tab(ui, state),
                    DashboardSubTab::Locations => render_locations_tab(ui, state),
                    DashboardSubTab::ExternalPlugins => render_plugins_settings_tab(ui, state),
                    DashboardSubTab::VstClap => render_plugins_tab(ui, state),
                    DashboardSubTab::NativeDevices => render_native_devices(ui, state),
                    DashboardSubTab::McpServers => render_mcp_tab(ui, state),
                    DashboardSubTab::About => render_about_tab(ui),
                    DashboardSubTab::Shortcuts => render_shortcuts_tab(ui, state),
                }
            });
    });
}

fn render_search_bar(ui: &mut Ui, query: &mut String, width: f32) {
    render_search_bar_hint(ui, query, width, "Type to search...", "dash_search");
}

fn render_search_bar_hint(ui: &mut Ui, query: &mut String, width: f32, hint: &str, id_salt: &str) {
    let h = 26.0;
    let (rect, _) = ui.allocate_exact_size(vec2(width, h), Sense::hover());

    ui.painter().rect(
        rect,
        CornerRadius::same(3),
        DASH_SEARCH_BG,
        Stroke::new(1.0_f32, DASH_SEARCH_BORDER),
        StrokeKind::Inside,
    );

    // Icono lupa minimalista
    let icon_c = pos2(rect.min.x + 14.0, rect.center().y - 1.0);
    let icon_col = Color32::from_rgb(0x80, 0x80, 0x80);
    ui.painter().circle_stroke(icon_c, 4.2, Stroke::new(1.2_f32, icon_col));
    ui.painter().line_segment(
        [pos2(icon_c.x + 3.0, icon_c.y + 3.0), pos2(icon_c.x + 6.2, icon_c.y + 6.2)],
        Stroke::new(1.2_f32, icon_col),
    );

    // Campo de texto
    let edit_rect = Rect::from_min_max(
        pos2(rect.min.x + 26.0, rect.min.y + 2.0),
        pos2(rect.max.x - 26.0, rect.max.y - 2.0),
    );
    ui.allocate_new_ui(UiBuilder::new().max_rect(edit_rect), |ui| {
        let edit = TextEdit::singleline(query)
            .id_salt(id_salt)
            .frame(false)
            .hint_text(RichText::new(hint).color(Color32::from_rgb(0x70, 0x70, 0x70)))
            .text_color(TEXT_PRIMARY)
            .desired_width(edit_rect.width());
        ui.add(edit);
    });

    // Botón × para limpiar búsqueda
    if !query.is_empty() {
        let clr_rect = Rect::from_center_size(pos2(rect.max.x - 14.0, rect.center().y), vec2(18.0, 18.0));
        let clr_resp = ui.interact(clr_rect, ui.id().with(("dash_search_clear", id_salt)), Sense::click());
        let c = clr_rect.center();
        let col = if clr_resp.hovered() { Color32::WHITE } else { icon_col };
        ui.painter().line_segment([pos2(c.x - 3.5, c.y - 3.5), pos2(c.x + 3.5, c.y + 3.5)], Stroke::new(1.2_f32, col));
        ui.painter().line_segment([pos2(c.x + 3.5, c.y - 3.5), pos2(c.x - 3.5, c.y + 3.5)], Stroke::new(1.2_f32, col));
        if clr_resp.clicked() {
            query.clear();
        }
    }
}

// =========================================================================
// SUB-VISTAS DE USER
// =========================================================================

fn render_recent_projects(ui: &mut Ui, state: &mut AppState, is_open: &mut bool) {
    let query = state.control_panel_state.search_query.trim().to_lowercase();

    // Proyecto actualmente abierto
    if let Some(current) = state.project_path.clone() {
        let name = current
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Untitled Project")
            .to_string();
        if query.is_empty() || name.to_lowercase().contains(&query) {
            if render_project_row(ui, &name, "Current active session", "Active", ("curr_proj", 0)) {
                *is_open = false;
            }
        }
    }

    let recents = state.control_panel_state.recent_projects.clone();
    let mut shown = 0usize;
    for (idx, path) in recents.iter().enumerate() {
        if state.project_path.as_ref() == Some(path) {
            continue;
        }
        let name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Project")
            .to_string();
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_uppercase();
        if !query.is_empty() && !name.to_lowercase().contains(&query) && !ext.to_lowercase().contains(&query) {
            continue;
        }
        shown += 1;
        let subtitle = format!("{} · {}", ext, path.display());
        if render_project_row(ui, &name, &subtitle, "Open", ("recent_proj", idx)) {
            if let Err(err) = project::load(state, path) {
                state.control_panel_state.status_notice = Some(format!("Error al abrir: {}", err));
            } else {
                state.project_path = Some(path.clone());
                state.project_dirty = false;
                state.control_panel_state.record_recent(path);
                *is_open = false;
            }
        }
    }

    if state.project_path.is_none() && shown == 0 {
        ui.add_space(18.0);
        ui.label(
            RichText::new("No recent projects yet.")
                .size(13.0)
                .color(TEXT_MUTED),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new("Use \"New Project...\" or \"Open File...\" on the left to start a .oplf (OpenLive) or .opsf (OpenStudio) session.")
                .size(11.5)
                .color(Color32::from_rgb(0x76, 0x76, 0x76)),
        );
    }

    if let Some(notice) = &state.control_panel_state.status_notice {
        ui.add_space(10.0);
        ui.label(RichText::new(notice).size(11.5).color(ACCENT_ORANGE));
    }
}

fn render_quick_start(ui: &mut Ui, state: &mut AppState, is_open: &mut bool) {
    render_section_title(ui, "Quick Start");
    ui.add_space(8.0);

    let mode_name = match state.mode {
        AppMode::OpenLive => "OpenLive (Session Matrix)",
        AppMode::OpenStudio => "OpenStudio (Linear Arranger)",
    };

    if render_project_row(
        ui,
        "Switch to OpenLive Mode",
        "Clip launcher, live performance matrix & scenes",
        if state.mode == AppMode::OpenLive { "Active" } else { "Switch" },
        ("qs_live", 0),
    ) {
        state.mode = AppMode::OpenLive;
        state.openlive_view = OpenLiveView::SessionMatrix;
        *is_open = false;
    }

    if render_project_row(
        ui,
        "Switch to OpenStudio Mode",
        "Linear timeline arranger, tracks & automation",
        if state.mode == AppMode::OpenStudio { "Active" } else { "Switch" },
        ("qs_studio", 1),
    ) {
        state.mode = AppMode::OpenStudio;
        state.openstudio_view = OpenStudioView::Playlist;
        *is_open = false;
    }

    if render_project_row(
        ui,
        "Configure Audio Engine",
        &format!(
            "{:?} · {} Hz · {} samples",
            state.audio_settings_state.selected_backend,
            state.audio_settings_state.sample_rate,
            state.audio_settings_state.buffer_size
        ),
        "Configure",
        ("qs_audio", 2),
    ) {
        state.control_panel_state.top_tab = DashboardTopTab::Settings;
        state.control_panel_state.sub_tab = DashboardSubTab::Audio;
    }

    ui.add_space(12.0);
    ui.label(
        RichText::new(format!("Current workspace mode: {}", mode_name))
            .size(11.5)
            .color(TEXT_MUTED),
    );
}

fn render_my_projects(ui: &mut Ui, state: &mut AppState, is_open: &mut bool) {
    let query = state.control_panel_state.search_query.trim().to_lowercase();
    let files = discover_workspace_projects();
    if files.is_empty() {
        ui.add_space(12.0);
        ui.label(
            RichText::new("No .oplf or .opsf project files found in the current workspace directory.")
                .size(12.0)
                .color(TEXT_MUTED),
        );
        return;
    }
    for (idx, path) in files.iter().enumerate() {
        let name = path.file_stem().and_then(|s| s.to_str()).unwrap_or("Project");
        if !query.is_empty() && !name.to_lowercase().contains(&query) {
            continue;
        }
        let subtitle = path.display().to_string();
        if render_project_row(ui, name, &subtitle, "Open", ("my_proj", idx)) {
            if project::load(state, path).is_ok() {
                state.project_path = Some(path.clone());
                state.project_dirty = false;
                state.control_panel_state.record_recent(path);
                *is_open = false;
            }
        }
    }
}

fn render_templates(ui: &mut Ui, state: &mut AppState, is_open: &mut bool) {
    let query = state.control_panel_state.search_query.trim().to_lowercase();
    let templates = [
        ("Empty OpenLive Session", "4 tracks · Session Matrix · 140 BPM", AppMode::OpenLive),
        ("Empty OpenStudio Arrangement", "Linear Timeline · Arranger View · 140 BPM", AppMode::OpenStudio),
    ];
    for (idx, (name, desc, mode)) in templates.iter().enumerate() {
        if !query.is_empty() && !name.to_lowercase().contains(&query) {
            continue;
        }
        if render_project_row(ui, name, desc, "Create", ("tpl", idx)) {
            menu_bar::new_project(state);
            state.mode = *mode;
            *is_open = false;
        }
    }
}

// =========================================================================
// SUB-VISTAS DE SETTINGS (ESTILO BITWIG)
// =========================================================================

fn render_interface_tab(ui: &mut Ui, state: &mut AppState) {
    let s = &mut state.control_panel_state.settings;

    render_settings_section(ui, "Language", |ui| {
        let langs = ["English", "Español", "Japanese"];
        let current = langs.get(s.language_idx).copied().unwrap_or("English");
        if let Some(idx) = bitwig_dropdown(ui, current, &langs, ui.available_width(), "ui_lang") {
            s.language_idx = idx;
        }
    });

    render_settings_section(ui, "Display Profile", |ui| {
        let profiles = ["Single Display (Small)", "Single Display (Large)", "Dual Display"];
        let current = profiles.get(s.display_profile_idx).copied().unwrap_or("Single Display (Small)");
        if let Some(idx) = bitwig_dropdown(ui, current, &profiles, ui.available_width(), "ui_disp_prof") {
            s.display_profile_idx = idx;
        }
        ui.add_space(8.0);

        // Mini monitor azul estilo Bitwig
        ui.vertical_centered(|ui| {
            let (mon_rect, _) = ui.allocate_exact_size(vec2(138.0, 80.0), Sense::hover());
            ui.painter().rect(
                mon_rect,
                CornerRadius::same(2),
                Color32::from_rgb(0x88, 0xCA, 0xEC),
                Stroke::new(2.0_f32, Color32::from_rgb(0x2B, 0x6F, 0x99)),
                StrokeKind::Inside,
            );
            ui.painter().text(
                mon_rect.center(),
                Align2::CENTER_CENTER,
                "1",
                egui::FontId::proportional(13.0),
                Color32::from_rgb(0x21, 0x52, 0x70),
            );
            ui.add_space(6.0);
            ui.label(
                RichText::new("Scaling (Display 1)")
                    .size(11.0)
                    .strong()
                    .color(Color32::from_rgb(0xD8, 0xD8, 0xD8)),
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let total_w = 152.0;
                let pad = ((ui.available_width() - total_w) * 0.5).max(0.0);
                ui.add_space(pad);

                let (m_rect, _) = ui.allocate_exact_size(vec2(18.0, 20.0), Sense::hover());
                if paint_bitwig_button(ui, m_rect, "-", ("ui_scale_minus", 0)) && s.ui_scaling_percent > 50 {
                    s.ui_scaling_percent -= 25;
                    s.ui_scaling_auto = false;
                }
                bitwig_value_pill(ui, &format!("{}%", s.ui_scaling_percent), 44.0);
                let (p_rect, _) = ui.allocate_exact_size(vec2(18.0, 20.0), Sense::hover());
                if paint_bitwig_button(ui, p_rect, "+", ("ui_scale_plus", 0)) && s.ui_scaling_percent < 250 {
                    s.ui_scaling_percent += 25;
                    s.ui_scaling_auto = false;
                }
                ui.add_space(6.0);
                let (a_rect, _) = ui.allocate_exact_size(vec2(54.0, 20.0), Sense::hover());
                if paint_bitwig_toggle_button(ui, a_rect, "Auto", s.ui_scaling_auto, "ui_scale_auto") {
                    s.ui_scaling_auto = !s.ui_scaling_auto;
                    if s.ui_scaling_auto {
                        s.ui_scaling_percent = 100;
                    }
                }
            });
        });
    });

    render_settings_section(ui, "Contrast", |ui| {
        render_sub_row(ui, "Midtones", |ui| {
            bitwig_slider_box(ui, &mut s.contrast_midtones, 0.0, 100.0, "", "ui_c_mid");
        });
        render_sub_row(ui, "Black level", |ui| {
            bitwig_slider_box(ui, &mut s.contrast_black_level, 0.0, 100.0, "", "ui_c_blk");
        });
        render_sub_row(ui, "Grid Lines", |ui| {
            bitwig_slider_box(ui, &mut s.contrast_grid_lines, 0.0, 100.0, "", "ui_c_grd");
        });
    });

    render_settings_section(ui, "View", |ui| {
        render_sub_row(ui, "Meter mode", |ui| {
            bitwig_segmented(ui, &mut s.meter_mode_idx, &["Peak/RMS", "K-20"], "ui_meter_mode");
        });
        render_sub_row(ui, "Waveform display", |ui| {
            bitwig_segmented(ui, &mut s.waveform_display_idx, &["Linear", "Perceptual"], "ui_wave_disp");
        });
        render_sub_row(ui, "Playhead follow mode", |ui| {
            bitwig_segmented(ui, &mut s.playhead_follow_idx, &["Scroll by pages", "Continuous"], "ui_playhead_follow");
        });
    });

    render_settings_section(ui, "Workspace (Hikaru)", |ui| {
        let mut mode_idx = match state.mode {
            AppMode::OpenLive => 0,
            AppMode::OpenStudio => 1,
        };
        render_sub_row(ui, "Active mode", |ui| {
            if bitwig_segmented(ui, &mut mode_idx, &["OpenLive", "OpenStudio"], "ui_hk_mode") {
                state.mode = if mode_idx == 0 {
                    AppMode::OpenLive
                } else {
                    AppMode::OpenStudio
                };
            }
        });
        bitwig_checkbox(ui, &mut state.show_explorer, "Show File Browser", "ui_hk_browser");
        ui.add_space(4.0);
        bitwig_checkbox(ui, &mut state.show_dsp_rack, "Show Device Panel (F10)", "ui_hk_rack");
        ui.add_space(4.0);
        bitwig_checkbox(ui, &mut state.show_piano_roll, "Show Note Editor (F11)", "ui_hk_roll");
    });

    render_settings_section(ui, "Mouse", |ui| {
        render_sub_row(ui, "Middle-button navigation", |ui| {
            bitwig_segmented(ui, &mut s.middle_mouse_nav_idx, &["Pan", "Pan & Zoom"], "ui_mid_mouse");
        });
        ui.add_space(2.0);
        bitwig_checkbox(ui, &mut s.absolute_mouse_mode, "Absolute mouse mode", "ui_abs_mouse");
        ui.add_space(4.0);
        bitwig_checkbox(ui, &mut s.reverse_zoom_direction, "Reverse zoom direction", "ui_rev_zoom");
    });

    render_settings_section_last(ui, "Transport", |ui| {
        bitwig_checkbox(ui, &mut s.show_loop_region, "Show loop region", "ui_show_loop");
    });
}

fn render_behavior_tab(ui: &mut Ui, state: &mut AppState) {
    let s = &mut state.control_panel_state.settings;

    render_settings_section(ui, "Update notifications", |ui| {
        bitwig_checkbox(
            ui,
            &mut s.notify_early_access,
            "Tell me about \"Early Access\" releases",
            "beh_early",
        );
    });

    render_settings_section(ui, "Open on start", |ui| {
        bitwig_segmented(
            ui,
            &mut s.open_on_start_idx,
            &["Dashboard", "New Project", "Last Project"],
            "beh_open_start",
        );
    });

    render_settings_section(ui, "Template", |ui| {
        bitwig_checkbox(
            ui,
            &mut s.use_template_new_project,
            "Use a template for new Projects",
            "beh_use_tpl",
        );
    });

    render_settings_section(ui, "Audio Import", |ui| {
        let stretch_opts = ["Sync to Project", "Raw", "Repitch"];
        let tempo_opts = ["Detect Tempo Changes", "Constant Tempo", "Off"];
        let start_opts = ["Sample Start", "First Transient"];
        render_sub_row(ui, "Stretch behavior", |ui| {
            if let Some(i) = bitwig_dropdown(ui, stretch_opts[s.stretch_behavior_idx], &stretch_opts, ui.available_width(), "beh_stretch") {
                s.stretch_behavior_idx = i;
            }
        });
        render_sub_row(ui, "Tempo analysis", |ui| {
            if let Some(i) = bitwig_dropdown(ui, tempo_opts[s.tempo_analysis_idx], &tempo_opts, ui.available_width(), "beh_tempo") {
                s.tempo_analysis_idx = i;
            }
        });
        render_sub_row(ui, "Start clip from:", |ui| {
            if let Some(i) = bitwig_dropdown(ui, start_opts[s.start_clip_from_idx], &start_opts, ui.available_width(), "beh_clip_start") {
                s.start_clip_from_idx = i;
            }
        });
    });

    render_settings_section(ui, "Defaults", |ui| {
        let imp_modes = ["Stretch HD", "Stretch", "Elastique", "Raw"];
        let rec_modes = ["Stretch", "Stretch HD", "Raw"];
        render_sub_row(ui, "New track volume", |ui| {
            ui.horizontal(|ui| {
                bitwig_value_pill(ui, &format!("{:.1} dB", s.new_track_volume_db), 64.0);
                let (m, _) = ui.allocate_exact_size(vec2(18.0, 20.0), Sense::hover());
                if paint_bitwig_button(ui, m, "-", ("beh_vol_m", 0)) {
                    s.new_track_volume_db = (s.new_track_volume_db - 1.0).max(-60.0);
                }
                let (p, _) = ui.allocate_exact_size(vec2(18.0, 20.0), Sense::hover());
                if paint_bitwig_button(ui, p, "+", ("beh_vol_p", 0)) {
                    s.new_track_volume_db = (s.new_track_volume_db + 1.0).min(6.0);
                }
            });
        });
        render_sub_row(ui, "Import / processing stretch mode", |ui| {
            if let Some(i) = bitwig_dropdown(ui, imp_modes[s.import_stretch_mode_idx], &imp_modes, ui.available_width(), "beh_imp_mode") {
                s.import_stretch_mode_idx = i;
            }
        });
        render_sub_row(ui, "Record / bounce stretch mode", |ui| {
            if let Some(i) = bitwig_dropdown(ui, rec_modes[s.record_stretch_mode_idx], &rec_modes, ui.available_width(), "beh_rec_mode") {
                s.record_stretch_mode_idx = i;
            }
        });
    });

    render_settings_section(ui, "Fades", |ui| {
        render_sub_row(ui, "Default fade length", |ui| {
            ui.horizontal(|ui| {
                bitwig_value_pill(ui, &format!("{:.1} ms", s.default_fade_ms), 64.0);
                let (m, _) = ui.allocate_exact_size(vec2(18.0, 20.0), Sense::hover());
                if paint_bitwig_button(ui, m, "-", ("beh_fade_m", 0)) {
                    s.default_fade_ms = (s.default_fade_ms - 1.0).max(0.0);
                }
                let (p, _) = ui.allocate_exact_size(vec2(18.0, 20.0), Sense::hover());
                if paint_bitwig_button(ui, p, "+", ("beh_fade_p", 0)) {
                    s.default_fade_ms = (s.default_fade_ms + 1.0).min(100.0);
                }
            });
        });
        bitwig_checkbox(
            ui,
            &mut s.auto_create_fades,
            "Automatically create fades on audio clip/event edits",
            "beh_auto_fade",
        );
    });

    render_settings_section(ui, "Sequencer", |ui| {
        render_sub_row(ui, "Latency", |ui| {
            bitwig_value_pill(ui, &format!("{} ms", s.sequencer_latency_ms), 64.0);
        });
    });

    render_settings_section(ui, "Device", |ui| {
        bitwig_checkbox(
            ui,
            &mut s.floating_windows_follow_track,
            "Floating windows follow current track",
            "beh_float_follow",
        );
    });

    render_settings_section(ui, "Solo", |ui| {
        bitwig_checkbox(ui, &mut s.exclusive_solo, "Exclusive Solo", "beh_excl_solo");
    });

    render_settings_section(ui, "Select tracks when", |ui| {
        bitwig_checkbox(ui, &mut s.select_track_arranger, "Selecting clips on Arranger Timeline", "beh_sel_arr");
        ui.add_space(4.0);
        bitwig_checkbox(ui, &mut s.select_track_launcher, "Selecting clips in Clip Launcher", "beh_sel_lch");
    });

    render_settings_section(ui, "Set play start marker when", |ui| {
        bitwig_checkbox(ui, &mut s.set_play_start_arranger, "Selecting clips / time on Arranger", "beh_play_start");
    });

    render_settings_section_last(ui, "Resume Playback", |ui| {
        bitwig_checkbox(ui, &mut s.note_chase, "Note Chase", "beh_note_chase");
    });
}

fn render_audio_settings(ui: &mut Ui, state: &mut AppState) {
    let s = &mut state.control_panel_state.settings;

    ui.label(
        RichText::new("Audio System")
            .size(12.0)
            .strong()
            .color(Color32::from_rgb(0xE0, 0xE0, 0xE0)),
    );
    ui.add_space(6.0);

    let driver_names = ["HikaruNative", "PipeWire", "JACK", "ALSA", "PulseAudio"];
    let driver_idx = match state.audio_settings_state.selected_backend {
        AudioBackend::HikaruNative => 0,
        AudioBackend::PipeWire => 1,
        AudioBackend::Jack => 2,
        AudioBackend::Alsa => 3,
        AudioBackend::PulseAudio => 4,
    };
    render_two_col_row(ui, "Driver model", |ui| {
        if let Some(i) = bitwig_dropdown(ui, driver_names[driver_idx], &driver_names, ui.available_width(), "aud_driver") {
            state.audio_settings_state.selected_backend = match i {
                0 => AudioBackend::HikaruNative,
                1 => AudioBackend::PipeWire,
                2 => AudioBackend::Jack,
                3 => AudioBackend::Alsa,
                _ => AudioBackend::PulseAudio,
            };
        }
    });

    render_two_col_row(ui, "Selected Device(s)", |ui| {
        let devs = state.audio_settings_state.available_devices.clone();
        let refs: Vec<&str> = devs.iter().map(|d| d.as_str()).collect();
        let current = state.audio_settings_state.selected_device.clone();
        if let Some(i) = bitwig_dropdown(ui, &current, &refs, ui.available_width(), "aud_device") {
            if let Some(sel) = devs.get(i) {
                state.audio_settings_state.selected_device = sel.clone();
            }
        }
    });

    render_two_col_row(ui, "Name", |ui| {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
        ui.painter().rect_filled(r, CornerRadius::same(2), hex(0x232323));
        ui.painter().text(
            pos2(r.min.x + 8.0, r.center().y),
            Align2::LEFT_CENTER,
            &state.audio_settings_state.selected_device,
            egui::FontId::proportional(11.5),
            Color32::from_rgb(0xD8, 0xD8, 0xD8),
        );
    });

    let sr_opts = ["44100 Hz", "48000 Hz", "88200 Hz", "96000 Hz", "176400 Hz", "192000 Hz"];
    let sr_vals = [44100u32, 48000, 88200, 96000, 176400, 192000];
    let sr_cur = format!("{} Hz", state.audio_settings_state.sample_rate);
    render_two_col_row(ui, "Sample rate", |ui| {
        if let Some(i) = bitwig_dropdown(ui, &sr_cur, &sr_opts, ui.available_width(), "aud_sr") {
            state.audio_settings_state.sample_rate = sr_vals[i];
        }
    });

    render_two_col_row(ui, "Block size", |ui| {
        ui.horizontal(|ui| {
            let (auto_rect, _) = ui.allocate_exact_size(vec2(38.0, 28.0), Sense::hover());
            if paint_bitwig_toggle_button(ui, auto_rect, "auto", s.block_size_auto, "aud_blk_auto") {
                s.block_size_auto = !s.block_size_auto;
            }
            ui.add_space(6.0);
            ui.vertical(|ui| {
                let buf_sizes = [64u32, 128, 256, 512, 1024, 2048];
                let mut idx_f = buf_sizes
                    .iter()
                    .position(|&b| b == state.audio_settings_state.buffer_size)
                    .unwrap_or(1) as f32;
                let w = ui.available_width();
                let (sl_rect, resp) = ui.allocate_exact_size(vec2(w, 12.0), Sense::click_and_drag());
                ui.painter().rect_filled(sl_rect, CornerRadius::same(2), DASH_SEARCH_BG);
                let norm = idx_f / (buf_sizes.len() - 1) as f32;
                let thumb_x = sl_rect.min.x + norm * sl_rect.width();
                ui.painter().line_segment(
                    [pos2(thumb_x, sl_rect.min.y), pos2(thumb_x, sl_rect.max.y)],
                    Stroke::new(3.0_f32, DASH_ORANGE),
                );
                if (resp.clicked() || resp.dragged()) && sl_rect.width() > 1.0 {
                    if let Some(pos) = resp.interact_pointer_pos() {
                        let t = ((pos.x - sl_rect.min.x) / sl_rect.width()).clamp(0.0, 1.0);
                        let new_idx = (t * (buf_sizes.len() - 1) as f32).round() as usize;
                        idx_f = new_idx as f32;
                        state.audio_settings_state.buffer_size = buf_sizes[new_idx];
                        s.block_size_auto = false;
                    }
                }
                let _ = idx_f;
                let latency_ms = (state.audio_settings_state.buffer_size as f32
                    / state.audio_settings_state.sample_rate.max(1) as f32)
                    * 1000.0;
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!(
                            "{} samples / {:.2} ms",
                            state.audio_settings_state.buffer_size, latency_ms
                        ))
                        .size(11.0)
                        .color(DASH_ORANGE),
                    );
                });
            });
        });
    });

    render_two_col_row(ui, "Recording offset", |ui| {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
        ui.painter().rect_filled(r, CornerRadius::same(2), hex(0x232323));
        let off_ms = (s.recording_offset_samples as f32 / state.audio_settings_state.sample_rate.max(1) as f32) * 1000.0;
        ui.painter().text(
            pos2(r.max.x - 8.0, r.center().y),
            Align2::RIGHT_CENTER,
            format!("{} samples / {:.2} ms", s.recording_offset_samples, off_ms),
            egui::FontId::proportional(11.0),
            DASH_ORANGE,
        );
    });

    ui.add_space(10.0);
    // Outputs table estilo Bitwig
    ui.vertical_centered(|ui| {
        ui.label(RichText::new("Outputs").size(11.5).strong().color(TEXT_PRIMARY));
    });
    ui.add_space(4.0);
    Frame::NONE
        .fill(DASH_LIST_BG)
        .stroke(Stroke::new(1.0_f32, DASH_SECTION_LINE))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let (hdr_rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
            ui.painter().rect_filled(hdr_rect, 0.0, hex(0x252525));
            ui.painter().text(
                pos2(hdr_rect.min.x + 8.0, hdr_rect.center().y),
                Align2::LEFT_CENTER,
                "Stereo",
                egui::FontId::proportional(11.0),
                TEXT_MUTED,
            );
            ui.painter().text(
                pos2(hdr_rect.center().x + 6.0, hdr_rect.center().y),
                Align2::LEFT_CENTER,
                "Mono",
                egui::FontId::proportional(11.0),
                TEXT_MUTED,
            );
            let (row_rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
            ui.painter().text(
                pos2(row_rect.min.x + 8.0, row_rect.center().y),
                Align2::LEFT_CENTER,
                "Left/Right",
                egui::FontId::proportional(11.5),
                TEXT_PRIMARY,
            );
            ui.painter().text(
                pos2(row_rect.center().x + 6.0, row_rect.center().y - 7.0),
                Align2::LEFT_CENTER,
                "Left",
                egui::FontId::proportional(11.0),
                TEXT_PRIMARY,
            );
            ui.painter().text(
                pos2(row_rect.center().x + 6.0, row_rect.center().y + 7.0),
                Align2::LEFT_CENTER,
                "Right",
                egui::FontId::proportional(11.0),
                TEXT_PRIMARY,
            );
        });

    ui.add_space(12.0);
    ui.label(RichText::new("Named Audio Busses").size(11.5).strong().color(TEXT_PRIMARY));
    ui.add_space(6.0);
    ui.columns(2, |cols| {
        cols[0].vertical_centered(|ui| {
            ui.label(RichText::new("Inputs").size(11.0).strong().color(TEXT_MUTED));
            ui.label(RichText::new("+").size(14.0).color(TEXT_MUTED));
        });
        cols[1].vertical_centered(|ui| {
            ui.label(RichText::new("Outputs").size(11.0).strong().color(TEXT_MUTED));
            ui.label(RichText::new("+").size(14.0).color(TEXT_MUTED));
        });
    });
}

fn render_recording_tab(ui: &mut Ui, state: &mut AppState) {
    let s = &mut state.control_panel_state.settings;

    render_settings_section(ui, "Recording", |ui| {
        bitwig_checkbox(ui, &mut s.start_transport_on_record, "Start transport on record", "rec_start_tr");
        ui.add_space(4.0);
        bitwig_checkbox(ui, &mut s.write_automation_on_record, "Write automation on record", "rec_write_auto");
        ui.add_space(4.0);
        bitwig_checkbox(ui, &mut s.audio_latency_compensation, "Audio recording latency compensation", "rec_lat_comp");
    });

    render_settings_section(ui, "Auto-arm", |ui| {
        bitwig_checkbox(ui, &mut s.auto_arm_instrument, "Instrument tracks", "rec_arm_inst");
        ui.add_space(4.0);
        bitwig_checkbox(ui, &mut s.auto_arm_audio, "Audio tracks", "rec_arm_aud");
    });

    render_settings_section(ui, "Pre-roll", |ui| {
        bitwig_segmented(ui, &mut s.pre_roll_idx, &["None", "1", "2", "4"], "rec_preroll");
        ui.add_space(6.0);
        bitwig_checkbox(ui, &mut s.metronome_during_preroll, "Play metronome during pre-roll", "rec_metro");
    });

    render_settings_section(ui, "Record quantization", |ui| {
        bitwig_segmented(ui, &mut s.record_quantization_idx, &["Off", "1/32", "1/16", "1/8", "1/4"], "rec_quant");
        ui.add_space(6.0);
        bitwig_checkbox(ui, &mut s.quantize_note_length, "Quantize note length", "rec_quant_len");
    });

    render_settings_section_last(ui, "Created Audio", |ui| {
        let res_opts = ["16-bit", "24-bit", "32-bit float"];
        render_sub_row(ui, "Recording Resolution", |ui| {
            if let Some(i) = bitwig_dropdown(ui, res_opts[s.recording_resolution_idx], &res_opts, ui.available_width(), "rec_res") {
                s.recording_resolution_idx = i;
            }
        });
        render_sub_row(ui, "Bounce Resolution", |ui| {
            if let Some(i) = bitwig_dropdown(ui, res_opts[s.bounce_resolution_idx], &res_opts, ui.available_width(), "rec_bnc_res") {
                s.bounce_resolution_idx = i;
            }
        });
    });
}

fn render_controllers_tab(ui: &mut Ui, state: &mut AppState) {
    let s = &mut state.control_panel_state.settings;

    render_settings_section(ui, "Takeover mode", |ui| {
        let opts = ["Immediate", "Catch", "Relative scaling"];
        if let Some(i) = bitwig_dropdown(ui, opts[s.takeover_mode_idx], &opts, ui.available_width(), "ctrl_takeover") {
            s.takeover_mode_idx = i;
        }
    });

    render_settings_section_last(ui, "Controllers", |ui| {
        if s.configured_controllers.is_empty() {
            ui.label(
                RichText::new("No MIDI controllers added yet.")
                    .size(11.0)
                    .color(TEXT_MUTED),
            );
            ui.add_space(6.0);
        } else {
            for (idx, ctrl) in s.configured_controllers.clone().iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(ctrl).size(11.5).color(TEXT_PRIMARY));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let (rm_rect, _) = ui.allocate_exact_size(vec2(54.0, 20.0), Sense::hover());
                        if paint_bitwig_button(ui, rm_rect, "Remove", ("ctrl_rm", idx)) {
                            s.configured_controllers.remove(idx);
                        }
                    });
                });
                ui.add_space(4.0);
            }
        }
        let (add_rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::hover());
        if paint_bitwig_button(ui, add_rect, "+ Add Controller", ("ctrl_add", 0)) {
            let n = s.configured_controllers.len() + 1;
            s.configured_controllers.push(format!("Generic MIDI Keyboard #{n}"));
        }
    });
}

fn render_synchronization_tab(ui: &mut Ui, state: &mut AppState) {
    let s = &mut state.control_panel_state.settings;

    render_settings_section(ui, "Transport Sync (IN)", |ui| {
        render_sub_row(ui, "Sync method", |ui| {
            bitwig_segmented(ui, &mut s.sync_method_idx, &["Off", "MIDI Clock", "Ableton Link"], "sync_method");
        });
        if s.sync_method_idx == 1 {
            let inputs = ["None", "All MIDI Inputs", "Virtual MIDI Port"];
            render_sub_row(ui, "MIDI Input", |ui| {
                if let Some(i) = bitwig_dropdown(ui, inputs[s.midi_clock_input_idx], &inputs, ui.available_width(), "sync_midi_in") {
                    s.midi_clock_input_idx = i;
                }
            });
        } else if s.sync_method_idx == 2 {
            ui.add_space(4.0);
            bitwig_checkbox(
                ui,
                &mut s.ableton_link_start_stop,
                "Use Ableton Link Start and Stop Synchronization",
                "sync_link_ss",
            );
            ui.add_space(4.0);
            render_sub_row(ui, "Ableton Link Offset", |ui| {
                bitwig_value_pill(ui, &format!("{} ms", s.ableton_link_offset_ms), 64.0);
            });
        }
    });

    render_settings_section_last(ui, "MIDI Sync (OUT)", |ui| {
        let rates = ["24 FPS", "25 FPS", "29 FPS", "30 FPS"];
        render_sub_row(ui, "MTC Rate", |ui| {
            if let Some(i) = bitwig_dropdown(ui, rates[s.mtc_rate_idx], &rates, 110.0, "sync_mtc") {
                s.mtc_rate_idx = i;
            }
        });
    });
}

fn render_locations_tab(ui: &mut Ui, state: &mut AppState) {
    let s = &mut state.control_panel_state.settings;

    render_settings_section(ui, "My Projects", |ui| {
        ui.label(RichText::new("Location where your own projects get saved to by default").size(10.5).color(TEXT_MUTED));
        ui.add_space(3.0);
        bitwig_path_row(ui, &mut s.projects_path, "loc_proj");
    });

    render_settings_section(ui, "My Library", |ui| {
        ui.label(RichText::new("Location where your own content gets saved to by default").size(10.5).color(TEXT_MUTED));
        ui.add_space(3.0);
        bitwig_path_row(ui, &mut s.library_path, "loc_lib");
    });

    render_settings_section(ui, "Downloaded Packages", |ui| {
        ui.label(RichText::new("Location where Packages are installed").size(10.5).color(TEXT_MUTED));
        ui.add_space(3.0);
        bitwig_path_row(ui, &mut s.packages_path, "loc_pkg");
    });

    render_settings_section(ui, "Sound Content Locations", |ui| {
        let mut remove_idx = None;
        for (idx, p) in s.sound_locations.iter().enumerate() {
            ui.horizontal(|ui| {
                ui.label(RichText::new(p).size(11.0).color(TEXT_PRIMARY));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let (x_rect, _) = ui.allocate_exact_size(vec2(20.0, 18.0), Sense::hover());
                    if paint_bitwig_button(ui, x_rect, "×", ("loc_snd_rm", idx)) {
                        remove_idx = Some(idx);
                    }
                });
            });
        }
        if let Some(i) = remove_idx {
            s.sound_locations.remove(i);
        }
        ui.add_space(4.0);
        let (add_rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
        if paint_bitwig_button(ui, add_rect, "+ Add Location", ("loc_snd_add", 0)) {
            if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                s.sound_locations.push(folder.display().to_string());
            }
        }
    });

    render_settings_section(ui, "Plug-in Locations", |ui| {
        let mut custom = state.plugin_settings_state.custom_paths.clone();
        if custom.is_empty() {
            for p in ["~/.clap", "~/.vst", "~/.vst3", "/usr/lib/vst", "/usr/lib/vst3", "/usr/lib/clap"] {
                ui.label(RichText::new(p).size(11.0).color(TEXT_PRIMARY));
            }
        } else {
            for p in &custom {
                ui.label(RichText::new(p).size(11.0).color(TEXT_PRIMARY));
            }
        }
        ui.add_space(4.0);
        let (add_rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
        if paint_bitwig_button(ui, add_rect, "+ Add Location", ("loc_plg_add", 0)) {
            if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                custom.push(folder.display().to_string());
                state.plugin_settings_state.custom_paths = custom;
            }
        }
        ui.add_space(8.0);
        ui.label(RichText::new("Plug-ins to show in Browser").size(10.5).color(TEXT_MUTED));
        ui.add_space(3.0);
        bitwig_segmented(ui, &mut s.browser_plugins_mode_idx, &["All plug-ins", "Preferred formats"], "loc_plg_show");
        ui.add_space(6.0);
        bitwig_checkbox(ui, &mut s.prefer_clap, "Prefer CLAP over VST (when available)", "loc_pref_clap");
        ui.add_space(3.0);
        bitwig_checkbox(ui, &mut s.prefer_vst3, "Prefer VST 3 over VST 2 (when available)", "loc_pref_vst3");
        ui.add_space(3.0);
        bitwig_checkbox(ui, &mut s.prefer_64bit, "Prefer 64 bit over 32 bit (when available)", "loc_pref_64");
    });

    render_settings_section(ui, "My Controller Scripts", |ui| {
        ui.label(RichText::new("Location where your controller scripts are").size(10.5).color(TEXT_MUTED));
        ui.add_space(3.0);
        bitwig_path_row(ui, &mut s.controller_scripts_path, "loc_ctrl");
    });

    render_settings_section_last(ui, "Audio Analysis Cache", |ui| {
        ui.label(RichText::new("Location of extracted audio files and overview data").size(10.5).color(TEXT_MUTED));
        ui.add_space(3.0);
        bitwig_path_row(ui, &mut s.audio_cache_path, "loc_cache");
        ui.add_space(6.0);
        render_sub_row(ui, "Max cache size", |ui| {
            bitwig_value_pill(ui, "9.77 GB", 64.0);
        });
        render_sub_row(ui, "Minimum free space", |ui| {
            bitwig_value_pill(ui, "4.88 GB", 64.0);
        });
    });
}

fn render_plugins_settings_tab(ui: &mut Ui, state: &mut AppState) {
    let s = &mut state.control_panel_state.settings;

    ui.label(RichText::new("Plug-in Hosting Mode").size(12.0).strong().color(TEXT_PRIMARY));
    ui.add_space(6.0);

    ui.horizontal(|ui| {
        ui.label(RichText::new("Least resources").size(10.5).color(TEXT_MUTED));
        let w = (ui.available_width() - 75.0).max(60.0);
        let (arrow_rect, _) = ui.allocate_exact_size(vec2(w, 14.0), Sense::hover());
        let y = arrow_rect.center().y;
        ui.painter().line_segment(
            [pos2(arrow_rect.min.x + 6.0, y), pos2(arrow_rect.max.x - 6.0, y)],
            Stroke::new(1.2_f32, TEXT_MUTED),
        );
        ui.label(RichText::new("Most safe").size(10.5).color(TEXT_MUTED));
    });

    ui.add_space(4.0);
    let modes = ["with Hikaru", "Together", "by Vendor", "by Plug-in", "Individually"];
    bitwig_segmented(ui, &mut s.plugin_hosting_mode_idx, &modes, "plg_host_mode");
    ui.add_space(6.0);

    let desc = match s.plugin_hosting_mode_idx {
        0 => "Plug-ins are loaded within the audio engine. This requires the least memory, but any single plug-in can crash all audio.",
        1 => "Plug-ins are sandboxed together, separating them from the audio engine.",
        2 => "Individual sandboxes are created for each plug-in manufacturer. (This can be necessary when plug-ins need to communicate with one another.)",
        3 => "Individual sandboxes are created for each plug-in used. When a plug-in is used multiple times, its instances are sandboxed together, sometimes reducing the required memory.",
        _ => "Individual sandboxes are created for each instance of each plug-in used. This is the most memory-intensive option, but the safest.",
    };
    ui.label(RichText::new(desc).size(11.0).italics().color(TEXT_MUTED));

    ui.add_space(12.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new("Per Plug-in Overrides").size(12.0).strong().color(TEXT_PRIMARY));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let scan_label = if state.plugin_settings_state.is_scanning {
                "Scanning..."
            } else {
                "Rescan Plug-ins"
            };
            let (btn_rect, _) = ui.allocate_exact_size(vec2(116.0, 22.0), Sense::hover());
            if paint_bitwig_button(ui, btn_rect, scan_label, ("plg_set_rescan", 0)) {
                state.plugin_settings_state.start_scan();
            }
        });
    });
    ui.label(
        RichText::new("Selected plug-ins in this list will be hosted \"Individually\":")
            .size(11.0)
            .color(TEXT_MUTED),
    );
    ui.add_space(6.0);

    render_search_bar(ui, &mut s.plugin_override_search, ui.available_width());
    ui.add_space(4.0);

    Frame::NONE
        .fill(DASH_LIST_BG)
        .stroke(Stroke::new(1.0_f32, DASH_SECTION_LINE))
        .inner_margin(6.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ScrollArea::vertical()
                .id_salt("plg_overrides_scroll")
                .max_height(190.0)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let q = s.plugin_override_search.trim().to_lowercase();
                    let plugins = &state.plugin_settings_state.discovered_plugins;
                    if plugins.is_empty() {
                        ui.label(
                            RichText::new("No external plug-ins scanned yet. Click \"Rescan Plug-ins\" above.")
                                .size(11.0)
                                .color(TEXT_MUTED),
                        );
                    } else {
                        for (idx, p) in plugins.iter().enumerate() {
                            if !q.is_empty() && !p.name.to_lowercase().contains(&q) {
                                continue;
                            }
                            let label = format!("{} ({:?})", p.name, p.format);
                            let mut is_overridden = s.plugin_overrides.contains(&p.id);
                            let chk_id = format!("plg_ovr_{idx}");
                            if bitwig_checkbox(ui, &mut is_overridden, &label, &chk_id) {
                                if is_overridden {
                                    s.plugin_overrides.push(p.id.clone());
                                } else {
                                    s.plugin_overrides.retain(|id| id != &p.id);
                                }
                            }
                            ui.add_space(3.0);
                        }
                    }
                });
        });

    ui.add_space(8.0);
    ui.label(
        RichText::new("To manage the plug-ins known to Hikaru, go to Plug-in Locations on the Locations page.")
            .size(10.5)
            .color(TEXT_MUTED),
    );
    ui.add_space(6.0);
    ui.vertical_centered(|ui| {
        let err_count = state.plugin_settings_state.scan_errors.len();
        let lbl = if err_count > 0 {
            format!("Show plug-in errors ({err_count})")
        } else {
            "Show plug-in errors".to_string()
        };
        let (btn_rect, _) = ui.allocate_exact_size(vec2(148.0, 24.0), Sense::hover());
        if paint_bitwig_button(ui, btn_rect, &lbl, ("plg_show_err", 0)) {
            s.show_plugin_errors_modal = !s.show_plugin_errors_modal;
        }
    });
    if s.show_plugin_errors_modal && !state.plugin_settings_state.scan_errors.is_empty() {
        ui.add_space(6.0);
        for err in &state.plugin_settings_state.scan_errors {
            ui.label(RichText::new(err).size(10.5).color(ACCENT_ORANGE));
        }
    }
}

fn render_plugins_tab(ui: &mut Ui, state: &mut AppState) {
    ui.horizontal(|ui| {
        let scan_label = if state.plugin_settings_state.is_scanning {
            "Scanning..."
        } else {
            "Rescan Plugins"
        };
        let (btn_rect, _) = ui.allocate_exact_size(vec2(124.0, 26.0), Sense::hover());
        if paint_bitwig_button(ui, btn_rect, scan_label, ("plg_rescan", 0)) {
            state.plugin_settings_state.start_scan();
        }
        ui.add_space(10.0);
        let count = state.plugin_settings_state.discovered_plugins.len();
        ui.label(
            RichText::new(format!(
                "{} discovered · {}",
                count, state.plugin_settings_state.status_message
            ))
            .size(11.5)
            .color(TEXT_MUTED),
        );
    });

    ui.add_space(10.0);

    let query = state.control_panel_state.search_query.trim().to_lowercase();
    let plugins = state.plugin_settings_state.discovered_plugins.clone();
    if plugins.is_empty() {
        ui.label(
            RichText::new("No external VST3/CLAP plugins scanned yet. Click \"Rescan Plugins\" to scan standard system paths.")
                .size(11.5)
                .color(TEXT_MUTED),
        );
        return;
    }

    for (idx, plugin) in plugins.iter().enumerate() {
        if !query.is_empty()
            && !plugin.name.to_lowercase().contains(&query)
            && !plugin.vendor.to_lowercase().contains(&query)
        {
            continue;
        }
        let subtitle = format!("{:?} · {}", plugin.format, plugin.vendor);
        let _ = render_project_row(ui, &plugin.name, &subtitle, "Ready", ("vst_row", idx));
    }
}

fn render_native_devices(ui: &mut Ui, state: &mut AppState) {
    render_section_title(ui, "Hikaru Native Devices");
    ui.add_space(8.0);
    let query = state.control_panel_state.search_query.trim().to_lowercase();
    let devices = [
        ("Hikaru Wavetable", "Polyphonic wavetable synthesizer with 3D terrain visualizer"),
        ("Hikaru Sampler", "Multi-mode audio sample player & slicer"),
        ("Hikaru EQ", "Parametric equalizer for track & master shaping"),
        ("Hikaru Compressor", "Dynamics processor with threshold, ratio & makeup"),
        ("Hikaru Reverb", "Algorithmic stereo space reverb"),
        ("Hikaru Delay", "Stereo tempo-synced delay"),
    ];
    for (idx, (name, desc)) in devices.iter().enumerate() {
        if !query.is_empty() && !name.to_lowercase().contains(&query) {
            continue;
        }
        let _ = render_project_row(ui, name, desc, "Built-in", ("nat_dev", idx));
    }
}

fn render_mcp_tab(ui: &mut Ui, state: &mut AppState) {
    render_section_title(ui, "MCP Servers (Model Context Protocol)");
    ui.add_space(8.0);
    crate::views::mcp_port_settings::render_embedded(ui, state);
}

// =========================================================================
// SUB-VISTAS DE HELP & SHORTCUTS (ESTILO BITWIG)
// =========================================================================

fn render_about_tab(ui: &mut Ui) {
    ui.horizontal(|ui| {
        energy_core_logo_widget(ui, 54.0);
        ui.add_space(14.0);
        ui.vertical(|ui| {
            ui.label(
                RichText::new("Hikaru OpenLive & OpenStudio")
                    .size(16.0)
                    .strong()
                    .color(Color32::WHITE),
            );
            ui.label(
                RichText::new(format!("Version {}", VERSION))
                    .size(12.0)
                    .color(ACCENT_ORANGE),
            );
            ui.label(
                RichText::new("Hybrid clip-launcher & linear arrangement DAW")
                    .size(12.0)
                    .color(TEXT_MUTED),
            );
        });
    });

    ui.add_space(18.0);
    ui.label(
        RichText::new("License: GNU AGPL-3.0 (Application) · LGPL-3.0 (Project File Crates)")
            .size(11.5)
            .color(TEXT_SECONDARY),
    );
    ui.add_space(4.0);
    ui.label(
        RichText::new("Project formats: .oplf (OpenLive Session) and .opsf (OpenStudio Timeline)")
            .size(11.5)
            .color(TEXT_MUTED),
    );
}

fn render_shortcuts_tab(ui: &mut Ui, state: &mut AppState) {
    let s = &mut state.control_panel_state.settings;

    render_two_col_row(ui, "Edit shortcuts for", |ui| {
        bitwig_segmented(ui, &mut s.shortcuts_target_idx, &["Keyboard", "Controller"], "sc_target");
    });

    let mappings = ["Default keyboard mappings", "Custom mappings"];
    render_two_col_row(ui, "Choose mappings", |ui| {
        if let Some(i) = bitwig_dropdown(ui, mappings[s.shortcuts_mapping_idx], &mappings, ui.available_width(), "sc_map") {
            s.shortcuts_mapping_idx = i;
        }
    });

    ui.add_space(4.0);
    ui.columns(2, |cols| {
        let w0 = cols[0].available_width();
        render_search_bar_hint(
            &mut cols[0],
            &mut s.shortcuts_action_filter,
            w0,
            "Type to filter actions",
            "sc_act_f",
        );
        let w1 = cols[1].available_width();
        render_search_bar_hint(
            &mut cols[1],
            &mut s.shortcuts_key_filter,
            w1,
            "Press keyboard to filter",
            "sc_key_f",
        );
    });
    ui.add_space(6.0);

    let categories: &[(&str, &[(&str, &[&str])])] = &[
        (
            "File",
            &[
                ("Close", &["Ctrl+W"]),
                ("Import Impulses...", &[]),
                ("Import Wavetables...", &[]),
                ("New From Template...", &["Ctrl+Shift+N"]),
                ("New Project", &["Ctrl+N"]),
                ("Open...", &["Ctrl+O"]),
                ("Quit", &["Ctrl+Q", "Alt+F4"]),
                ("Save", &["Ctrl+S"]),
                ("Save as Template...", &[]),
                ("Save as...", &["Ctrl+Shift+S"]),
                ("Save to Library...", &[]),
            ],
        ),
        (
            "General",
            &[
                ("Adjust Value Down (fine)", &["Down", "Shift+Down"]),
                ("Adjust Value Step Down", &["Down", "Shift+Down"]),
                ("Adjust Value Step Up", &["Up", "Shift+Up"]),
                ("Adjust Value Up (fine)", &["Up", "Shift+Up"]),
                ("Apply Tempo Curve to Arranger", &[]),
                ("Auto-Crossfade", &["Ctrl+Shift+F"]),
                ("Auto-Fade", &["Ctrl+F"]),
                ("Bounce In Place (Post-Fader)", &["Ctrl+Shift+Alt+B"]),
                ("Bounce In Place (Pre-Fader)", &["Ctrl+Alt+B"]),
                ("Bounce In Place (Pre-FX)", &["Ctrl+B"]),
                ("Bounce...", &[]),
                ("Check for Updates...", &[]),
                ("Clear all Expressions", &[]),
                ("Clear selected Expression", &[]),
                ("Click button", &[]),
                ("Collect and Save...", &[]),
                ("Color Notes by Channel", &[]),
                ("Color Notes by Clip", &[]),
                ("Color Notes by Pitch Class", &[]),
                ("Color Notes by Velocity", &[]),
                ("Commander...", &["Ctrl+Enter"]),
                ("Consolidate", &["Ctrl+J"]),
                ("Convert to Audio Track", &[]),
                ("Convert to Hybrid Track", &[]),
                ("Convert to Instrument Track", &[]),
                ("Create New Control Surface Project", &[]),
                ("Cut Time", &["Ctrl+Shift+X"]),
                ("Detect Event Tempo", &[]),
                ("Detect Event Tempo...", &[]),
                ("Disable All Unused Sends", &[]),
                ("Double Content", &[]),
                ("DSP Performance Graph", &[]),
                ("Duplicate Time", &["Ctrl+Shift+D"]),
                ("Edit File Metadata...", &[]),
                ("Eraser tool", &["4", "'"]),
                ("Expand...", &[]),
                ("Extend Time Selection Range to First Item", &["Ctrl+Shift+Left"]),
                ("Extend Time Selection Range to Last Item", &["Ctrl+Shift+Right"]),
                ("Extend Time Selection Range to Next Item", &["Shift+Right"]),
                ("Extend Time Selection Range to Next Step", &["Shift+Right", "Ctrl+Shift+Right"]),
                ("Extend Time Selection Range to Previous Item", &["Shift+Left"]),
                ("Extend Time Selection Range to Previous Step", &["Shift+Left", "Ctrl+Shift+Left"]),
                ("Fade In to Here", &["Shift+7"]),
                ("Fade Out from Here", &["Shift+0"]),
                ("Focus/toggle Browser Panel", &["Alt+B"]),
                ("Fold to Takes...", &[]),
                ("Gain +1dB", &["Shift+Alt+Up"]),
                ("Gain +6dB", &["Alt+Up"]),
                ("Gain -1dB", &["Shift+Alt+Down"]),
                ("Gain -6dB", &["Alt+Down"]),
                ("Insert from Library...", &["B", "Insert"]),
                ("Insert Silence", &["Ctrl+Shift+P"]),
                ("Install Pack from File", &[]),
                ("Knife tool", &["5", "("]),
                ("Larger Beat Grid", &["."]),
                ("Larger Beat Grid Subdivision", &["Alt+,"]),
                ("Launch", &["Enter"]),
                ("Load Default Preset", &[]),
                ("Loop Selected Region", &["Ctrl+L"]),
                ("Make Events Fine/Alternate Amount Longer", &["Shift+Up", "Ctrl+Shift+Right"]),
                ("Make Events Fine/Alternate Amount Shorter", &["Shift+Down", "Ctrl+Shift+Left"]),
                ("Make Events One Step Longer", &["Up", "Ctrl+Right"]),
                ("Make Events One Step Shorter", &["Down", "Ctrl+Left"]),
                ("Make Legato", &["Ctrl+Shift+Alt+L"]),
                ("Move Time Selection One Event Earlier", &["Left"]),
                ("Move Time Selection One Event Later", &["Right"]),
                ("Move Time Selection One Step Earlier", &["Left", "Ctrl+Left"]),
                ("Move Time Selection One Step Later", &["Right", "Ctrl+Right"]),
                ("Move Time Selection to First Item", &["Ctrl+Left"]),
                ("Move Time Selection to Last Item", &["Ctrl+Right"]),
                ("Next history entry", &["Down"]),
                ("Normalize", &[]),
                ("Nudge Events Fine/Alternate Amount Backward", &["Shift+Left"]),
                ("Nudge Events Fine/Alternate Amount Forward", &["Shift+Right"]),
                ("Nudge Events One Step Backward", &["Left", "Alt+Left"]),
                ("Nudge Events One Step Forward", &["Right", "Alt+Right"]),
                ("Paste Time", &["Ctrl+Shift+V"]),
                ("Pen tool", &["3", "\""]),
                ("Pencil", &["2"]),
                ("Play from Left Edge of Current Editor", &[]),
                ("Play from Time Selection", &[]),
                ("Pointer", &["1"]),
                ("Pointer tool", &["1", "&"]),
                ("Previous history entry", &["Up"]),
                ("Pulse", &["4"]),
                ("Quantize", &["Q"]),
                ("Quantize Audio", &[]),
                ("Quantize Audio...", &[]),
                ("Quantize Length", &["Ctrl+Alt+L"]),
                ("Quantize...", &["Alt+Q"]),
                ("Ramp", &["5"]),
                ("Remove Time", &["Shift+Backspace", "Shift+Delete"]),
                ("Reset Fades", &["Ctrl+Alt+F"]),
                ("Reveal File", &[]),
                ("Reverse", &[]),
                ("Reverse Pattern", &[]),
                ("Save as Default Preset", &[]),
                ("Saw", &["6"]),
                ("Scale 200%", &[]),
                ("Scale 50%", &[]),
                ("Scale Each 200%", &[]),
                ("Scale Each 50%", &[]),
                ("Scale...", &[]),
                ("Select End Of Selection Range", &["Right"]),
                ("Select Next Auto Complete Item", &["Down"]),
                ("Select Next Track", &["Page Down"]),
                ("Select Previous Auto Complete Item", &["Up"]),
                ("Select Previous Track", &["Page Up"]),
                ("Select Start Of Selection Range", &["Left"]),
                ("Set Clip Start", &[]),
                ("Set Event Tempo...", &[]),
                ("Set Event to current Project Tempo", &[]),
                ("Set Object End", &["Shift+9"]),
                ("Set Object Start", &["Shift+8"]),
                ("Set Project Tempo", &[]),
                ("Settings", &["Ctrl+,"]),
                ("Show Advanced Settings", &[]),
                ("Show Control Script Console", &[]),
                ("Show Dashboard", &[]),
                ("Slice At Repeats", &[]),
                ("Slice In Place...", &[]),
                ("Slice to Drum Machine...", &[]),
                ("Slice to Multisample...", &[]),
                ("Slide Content Left", &["Alt+Left"]),
                ("Slide Content Right", &["Alt+Right"]),
                ("Slide Waveform to Next Onset", &[]),
                ("Slide Waveform to Previous Onset", &[]),
                ("Smaller Beat Grid", &[","]),
                ("Smaller Beat Grid Subdivision", &["Alt+."]),
                ("Split", &["Ctrl+E"]),
                ("Step", &["3"]),
                ("Swap Main and ALT Default Clip Launcher Settings", &[]),
                ("Time Selection tool", &["2", "é"]),
                ("Toggle Adaptive Beat Grid", &["/"]),
                ("Toggle Computer Keyboard Note Input", &[]),
                ("Toggle Expanded Device View of Selected Device", &[]),
                ("Toggle Lock on Selected Layers", &[]),
                ("Toggle Micro-pitch Editing", &["Shift+Alt+M"]),
                ("Toggle Snap", &["S"]),
                ("Toggle Snap to Events", &["Shift+/"]),
                ("Toggle Snap to Grid", &["Shift+,"]),
                ("Toggle Snap to Grid Offset", &["Shift+."]),
                ("Toggle Undocked Expanded Device View of Track", &[]),
                ("Toggle Visibility on Selected Layers", &[]),
                ("Transpose a Semitone Down", &["Alt+-"]),
                ("Transpose a Semitone Up", &["Alt++"]),
                ("Transpose an Octave Down", &["Shift+Alt+-"]),
                ("Transpose an Octave Up", &["Shift+Alt++"]),
                ("Triangle", &["7"]),
                ("Unlock All Layers", &[]),
            ],
        ),
        (
            "Editing",
            &[
                ("Activate", &[]),
                ("Alternate Copy", &["Ctrl+Shift+C"]),
                ("Alternate Cut", &["Ctrl+Shift+X"]),
                ("Alternate Delete", &["Ctrl+Backspace", "Ctrl+Delete"]),
                ("Alternate Duplicate", &["Ctrl+Shift+D"]),
                ("Alternate Paste", &["Ctrl+Shift+V"]),
                ("Copy", &["Ctrl+C", "Ctrl+Insert"]),
                ("Cut", &["Ctrl+X", "Shift+Delete"]),
                ("Deactivate", &[]),
                ("Delete", &["Backspace", "Delete"]),
                ("Duplicate", &["Ctrl+D"]),
                ("Group", &["Ctrl+G"]),
                ("Paste", &["Ctrl+V", "Shift+Insert"]),
                ("Redo", &["Ctrl+Y", "Ctrl+Shift+Z"]),
                ("Rename", &["Ctrl+R"]),
                ("Switch between Object and Time Selection", &["Ctrl+T"]),
                ("Toggle Active/Mute State", &["Alt+A"]),
                ("Toggle On / Off", &[]),
                ("Turn Off", &[]),
                ("Turn On", &[]),
                ("Undo", &["Ctrl+Z"]),
                ("Ungroup", &["Ctrl+Shift+G"]),
            ],
        ),
        (
            "Navigation",
            &[
                ("Activate item", &["Enter"]),
                ("Collapse Item", &["Left"]),
                ("Enter Group", &[]),
                ("Exit Group", &[]),
                ("Expand Item", &["Right"]),
                ("Focus next field", &["Tab"]),
                ("Focus next panel", &[]),
                ("Focus panel above", &["Ctrl+Shift+Up"]),
                ("Focus panel below", &["Ctrl+Shift+Down"]),
                ("Focus panel to the left", &["Ctrl+Shift+Left"]),
                ("Focus panel to the right", &["Ctrl+Shift+Right"]),
                ("Focus previous field", &["Shift+Tab"]),
                ("Focus previous panel", &[]),
                ("Focus widget above", &["Up"]),
                ("Focus widget below", &["Down"]),
                ("Focus widget to the left", &["Left"]),
                ("Focus widget to the right", &["Right"]),
                ("Select Next Project", &["Ctrl+Tab"]),
                ("Select Next Project and Activate Audio Engine", &[]),
                ("Select Next Tab", &["Ctrl+Down", "Ctrl+Right"]),
                ("Select Previous Project", &["Ctrl+Shift+Tab"]),
                ("Select Previous Project and Activate Audio Engine", &[]),
                ("Select Previous Tab", &["Ctrl+Up", "Ctrl+Left"]),
                ("Select Project", &[]),
                ("Select Project and Activate Audio Engine", &[]),
                ("Toggle children expanded state", &["Ctrl+Enter"]),
                ("Toggle expanded state", &[]),
                ("Toggle siblings expanded state", &["Shift+Enter"]),
            ],
        ),
        (
            "Selection",
            &[
                ("Deselect All", &["Ctrl+Shift+A"]),
                ("Extend selection range to first item", &["Ctrl+Shift+Up"]),
                ("Extend Selection Range to First Lane", &[]),
                ("Extend selection range to item above", &["Shift+Up"]),
                ("Extend selection range to item below", &["Shift+Down"]),
                ("Extend selection range to item to left", &["Shift+Left"]),
                ("Extend selection range to item to right", &["Shift+Right"]),
                ("Extend selection range to last item", &["Ctrl+Shift+Down"]),
                ("Extend Selection Range to Last Lane", &[]),
                ("Extend selection range to next item", &["Shift+Down"]),
                ("Extend Selection Range to Next Lane", &["Shift+Down", "Shift+Right"]),
                ("Extend Selection Range to Previous Item", &["Shift+Up"]),
                ("Extend Selection Range to Previous Lane", &["Shift+Up", "Shift+Left"]),
                ("Extend selection to first item", &["Ctrl+Shift+Home"]),
                ("Extend Selection to First Lane", &[]),
                ("Extend selection to item above", &["Ctrl+Shift+Up"]),
                ("Extend selection to item below", &["Ctrl+Shift+Down"]),
                ("Extend selection to item to left", &["Ctrl+Shift+Left"]),
                ("Extend selection to item to right", &["Ctrl+Shift+Right"]),
                ("Extend selection to last item", &["Ctrl+Shift+End"]),
                ("Extend Selection to Last Lane", &[]),
                ("Extend Selection to Next Item", &[]),
                ("Extend Selection to Next Lane", &[]),
                ("Extend Selection to Previous Item", &[]),
                ("Extend Selection to Previous Lane", &[]),
                ("Move Cursor to First Lane", &[]),
                ("Move Cursor to Last Lane", &[]),
                ("Move Cursor to Next Lane", &["Ctrl+Down", "Ctrl+Right"]),
                ("Move Cursor to Previous Lane", &["Ctrl+Up", "Ctrl+Left"]),
                ("Move selection cursor down", &["Ctrl+Down"]),
                ("Move selection cursor left", &["Ctrl+Left"]),
                ("Move selection cursor right", &["Ctrl+Right"]),
                ("Move selection cursor to first item", &["Ctrl+Up"]),
                ("Move selection cursor to last item", &["Ctrl+Down"]),
                ("Move selection cursor to next item", &["Ctrl+Down", "Down"]),
                ("Move selection cursor to previous item", &["Ctrl+Up", "Up"]),
                ("Move selection cursor up", &["Ctrl+Up"]),
                ("Select All", &["Ctrl+A"]),
                ("Select first item", &["Home"]),
                ("Select item above", &["Up"]),
                ("Select item at cursor", &[]),
                ("Select item below", &["Down"]),
                ("Select Item in First Lane", &[]),
                ("Select Item in last Lane", &[]),
                ("Select Item in Next Lane", &["Down", "Right"]),
                ("Select Item in Previous Lane", &["Up", "Left"]),
                ("Select item to left", &["Left"]),
                ("Select item to right", &["Right"]),
                ("Select last item", &["End"]),
                ("Select Next Item", &["Down"]),
                ("Select Previous Item", &["Up", "Left", "Alt+L"]),
                ("Toggle selection of item at cursor", &["Ctrl+Space"]),
            ],
        ),
        (
            "Help",
            &[
                ("Show Item Help", &["F1"]),
                ("Show Online Learning...", &[]),
                ("User Guide (English)...", &[]),
                ("User Guide (German)...", &[]),
                ("User Guide (Japanese)...", &[]),
            ],
        ),
        (
            "Window Management",
            &[
                ("Decrease GUI Scaling", &[]),
                ("Full screen", &["F11"]),
                ("Increase GUI Scaling", &[]),
                ("Maximize window", &["Ctrl+M"]),
                ("Minimize window", &["Ctrl+Shift+M"]),
                ("Restore window", &[]),
            ],
        ),
        (
            "Dialogs",
            &[
                ("Cancel Dialog", &["Escape"]),
                ("No", &["N"]),
                ("OK", &["Enter"]),
                ("Yes", &["Y"]),
            ],
        ),
        (
            "Text Editing",
            &[
                ("Commit Text", &["Enter"]),
                ("Delete character to left of cursor", &["Backspace"]),
                ("Delete character to right of cursor", &["Delete"]),
                ("Insert new line", &["Numpad Enter", "Enter"]),
                ("Move cursor and extend selection down", &["Shift+Down"]),
                ("Move cursor and extend selection left", &["Shift+Left"]),
                ("Move cursor and extend selection right", &["Shift+Right"]),
                ("Move cursor and extend selection to end of document", &["Ctrl+Shift+End", "Super+Shift+Down"]),
                ("Move cursor and extend selection to end of line", &["Ctrl+Shift+E", "Shift+End", "Super+Shift+Right"]),
                ("Move cursor and extend selection to start of document", &["Ctrl+Shift+Home", "Super+Shift+Up"]),
                ("Move cursor and extend selection to start of line", &["Ctrl+Shift+A", "Shift+Home", "Super+Shift+Left"]),
                ("Move cursor and extend selection up", &["Shift+Up"]),
                ("Move cursor and extend selection word left", &["Ctrl+Shift+Left", "Shift+Alt+Left"]),
                ("Move cursor and extend selection word right", &["Ctrl+Shift+Right", "Shift+Alt+Right"]),
                ("Move cursor down", &["Down"]),
                ("Move cursor left", &["Left"]),
                ("Move cursor right", &["Right"]),
                ("Move cursor to end of document", &["Ctrl+End", "Super+Down"]),
                ("Move cursor to End of Line", &["Ctrl+E", "End", "Super+Right"]),
                ("Move cursor to start of document", &["Ctrl+Home", "Super+Up"]),
                ("Move cursor to Start of Line", &["Ctrl+A", "Home", "Super+Left"]),
                ("Move cursor up", &["Up"]),
                ("Move cursor word left", &["Ctrl+Left", "Alt+Left"]),
                ("Move cursor word right", &["Ctrl+Right", "Alt+Right"]),
                ("Reload", &["Ctrl+R"]),
                ("Stop Editing Text", &["Escape"]),
            ],
        ),
        (
            "Search",
            &[
                ("Invoke search-field action", &["Tab"]),
            ],
        ),
        (
            "Zooming",
            &[
                ("Zoom In Horizontally", &["Ctrl++", "Ctrl+=", "Numpad +", "Zoom In"]),
                ("Zoom In Vertically", &["Ctrl+Shift++", "Ctrl+Shift+=", "Shift+Numpad +", "Shift+Zoom In"]),
                ("Zoom Out Horizontally", &["Ctrl+-", "Numpad -", "Zoom Out"]),
                ("Zoom Out Vertically", &["Ctrl+Shift+-", "Shift+Numpad -", "Shift+Zoom Out"]),
                ("Zoom to Fit", &["Ctrl+0"]),
                ("Zoom to Fit Selection", &[]),
                ("Zoom to Fit Selection Or All", &["Z"]),
                ("Zoom to Fit Selection or Previous", &[]),
            ],
        ),
        (
            "Project",
            &[
                ("Activate Engine for Project", &["F12"]),
                ("Add Audio Track", &["Ctrl+Shift+T"]),
                ("Add FX Track", &["Ctrl+Alt+T"]),
                ("Add Group Track", &["Ctrl+Alt+G"]),
                ("Add Instrument Track", &["Ctrl+T"]),
                ("Add Scene", &["Ctrl+I"]),
                ("Automation Follows Clip Editing", &[]),
                ("Continue Play Transport", &["Shift+Play"]),
                ("Continue Playback or Stop", &["Shift+P", "Shift+Space"]),
                ("Decrease Tempo One Bpm", &[]),
                ("Decrease Tempo One Tenth Bpm", &[]),
                ("Delete All Automation Owned by Selection", &[]),
                ("Delete All Project Automation", &[]),
                ("Export Audio...", &["Ctrl+Shift+B"]),
                ("Export DAWproject...", &[]),
                ("Export MIDI...", &[]),
                ("Fold/unfold All Group Tracks", &[]),
                ("Fold/unfold Top Level Group Tracks", &[]),
                ("Follow Playhead", &[]),
                ("Global Arm Off", &[]),
                ("Global Mute Off", &[]),
                ("Global Solo Off", &[]),
                ("Increase Tempo One Bpm", &[]),
                ("Increase Tempo One Tenth Bpm", &[]),
                ("Move Playback Start Time One Step Backward", &[]),
                ("Move Playback Start Time One Step Forward", &[]),
                ("Play from Start, or Stop Transport", &["Alt+P", "Alt+Space"]),
                ("Play or Pause Transport", &[]),
                ("Play or Stop Transport", &["P", "Space"]),
                ("Play Transport", &["Play"]),
                ("Play Transport from Start", &["Alt+Play"]),
                ("Reset Vu Meters", &[]),
                ("Restore Automation Control", &[]),
                ("Select Track 1", &[]),
                ("Select Track 2", &[]),
                ("Select Track 3", &[]),
                ("Select Track 4", &[]),
                ("Select Track 5", &[]),
                ("Select Track 6", &[]),
                ("Select Track 7", &[]),
                ("Select Track 8", &[]),
                ("Select Track 9", &[]),
                ("Select Track 10", &[]),
                ("Select Track 11", &[]),
                ("Select Track 12", &[]),
                ("Select Track 13", &[]),
                ("Select Track 14", &[]),
                ("Select Track 15", &[]),
                ("Select Track 16", &[]),
                ("Select Track 17", &[]),
                ("Select Track 18", &[]),
                ("Start Master Recording", &[]),
                ("Stop Master Recording", &[]),
                ("Stop Playback of All Tracks", &[]),
                ("Stop Playback of Selected Tracks", &[]),
                ("Stop Transport", &["Stop"]),
                ("Switch Playback to Arranger for All Tracks", &[]),
                ("Switch Playback to Arranger for Selected Tracks", &[]),
                ("Tap Tempo", &["Ctrl+Alt+Space"]),
                ("Toggle Arranger Automation Write", &[]),
                ("Toggle Arranger Loop", &[]),
                ("Toggle Arranger Overdub", &[]),
                ("Toggle Groove", &[]),
                ("Toggle Master Recording", &[]),
                ("Toggle Metronome", &[]),
                ("Toggle Punch-In", &[]),
                ("Toggle Punch-Out", &[]),
                ("Toggle Record", &["F9"]),
                ("Toggle Track Arm", &[]),
                ("Toggle Track Mute", &[]),
                ("Toggle Track Solo", &[]),
            ],
        ),
        (
            "Clip Launcher",
            &[
                ("Add Scene from Playing Clips", &["Ctrl+Shift+I"]),
                ("Launch Next Scene", &[]),
                ("Launch Next Slot (relative to playing clip)", &[]),
                ("Launch Previous Scene", &[]),
                ("Launch Previous Slot (relative to playing clip)", &[]),
                ("Launch Scene 1", &[]),
                ("Launch Scene 2", &[]),
                ("Launch Scene 3", &[]),
                ("Launch Scene 4", &[]),
                ("Launch Scene 5", &[]),
                ("Launch Scene 6", &[]),
                ("Launch Scene 7", &[]),
                ("Launch Scene 8", &[]),
                ("Launch Scene 9", &[]),
                ("Launch Scene 10", &[]),
                ("Launch Scene 11", &[]),
                ("Launch Scene 12", &[]),
                ("Launch Scene At Cursor", &[]),
                ("Launch Slot 1", &[]),
                ("Launch Slot 2", &[]),
                ("Launch Slot 3", &[]),
                ("Launch Slot 4", &[]),
                ("Launch Slot 5", &[]),
                ("Launch Slot 6", &[]),
                ("Launch Slot 7", &[]),
                ("Launch Slot 8", &[]),
                ("Launch Slot 9", &[]),
                ("Launch Slot 10", &[]),
                ("Remove/restore Stop Button", &[]),
                ("Scroll to Next Scene", &[]),
                ("Scroll to Previous Scene", &[]),
                ("Target Selected Scene", &[]),
                ("Toggle Clip Launcher Automation Write", &[]),
                ("Toggle Clip Launcher Overdub", &[]),
            ],
        ),
        (
            "Panel Management",
            &[
                ("Focus Track Header Area", &["T", "Alt+T"]),
                ("Focus/toggle Arranger Timeline Panel", &["O", "Alt+O"]),
                ("Focus/toggle Automation Editor Panel", &["A", "Alt+A"]),
                ("Focus/toggle Clip Launcher Panel", &["L", "Alt+L"]),
                ("Focus/toggle Detail Editor Panel", &["E", "Alt+E"]),
                ("Focus/toggle Device Panel", &["D", "Alt+D"]),
                ("Focus/toggle Inspector Panel", &["I", "Alt+I"]),
                ("Focus/toggle Mixer Panel", &["M", "Alt+M"]),
                ("Focus/toggle On-screen Keyboard Panel", &[]),
                ("Focus/toggle Output Monitoring Panel", &[]),
                ("Focus/toggle Project Panel", &[]),
                ("Select Next Mode", &["Tab"]),
                ("Select Next Sub-panel", &["`"]),
                ("Select Previous Mode", &[]),
                ("Select Previous Sub-panel", &["Shift+`"]),
                ("Select Sub-panel 1", &["F5"]),
                ("Select Sub-panel 2", &["F6"]),
                ("Select Sub-panel 3", &["F7"]),
                ("Select Sub-panel 4", &["F8"]),
                ("Show Crossfades", &[]),
                ("Show Cue Markers", &["Shift+Alt+C"]),
                ("Show FX Tracks", &[]),
                ("Show Realtime Ruler", &[]),
                ("Show Sends", &[]),
                ("Show Track I/O", &[]),
                ("Show/hide Time Signature Markers", &[]),
                ("Switch to Mode 1", &[]),
                ("Switch to Mode 2", &[]),
                ("Switch to Mode 3", &[]),
                ("Switch to Mode 4", &[]),
                ("Toggle Arranger Timeline Panel", &[]),
                ("Toggle Automation Editor Panel", &["F2"]),
                ("Toggle Browser Panel", &[]),
                ("Toggle Clip Launcher", &[]),
                ("Toggle Detail Editor Panel", &["F1"]),
                ("Toggle Device Panel", &["F3"]),
                ("Toggle Edit View", &["Shift+Tab"]),
                ("Toggle File Browser Panel", &[]),
                ("Toggle Inspector Panel", &[]),
                ("Toggle Mappings Browser Panel", &[]),
                ("Toggle Mixer Panel", &["F4"]),
                ("Toggle Output Monitoring Panel", &[]),
                ("Toggle Project Panel", &[]),
                ("Toggle Track-timeline vs. Clip-content Editing", &["Alt+C"]),
                ("Toggle Visibility of Deactivated Channels", &[]),
            ],
        ),
        (
            "Arranger",
            &[
                ("Horizontally Zoom Arranger to Fit Selection or All", &[]),
                ("Insert Cue Marker Here", &[]),
                ("Jump Backward 8 Bars", &[]),
                ("Jump Forward 8 Bars", &[]),
                ("Jump to Beginning of Arrangement", &[]),
                ("Jump to Beginning of Arranger Loop", &[]),
                ("Jump to Beginning of Arranger Window", &[]),
                ("Jump to Beginning of Current Bar", &[]),
                ("Jump to Beginning of Next Bar", &[]),
                ("Jump to Beginning of Previous Bar", &[]),
                ("Jump to End of Arrangement", &[]),
                ("Jump to End of Arranger Loop", &[]),
                ("Jump to Next Cue Marker", &[]),
                ("Jump to Playback Start Time", &[]),
                ("Jump to Previous Cue Marker", &[]),
                ("Launch Arranger Cue Marker 1", &[]),
                ("Launch Arranger Cue Marker 2", &[]),
                ("Launch Arranger Cue Marker 3", &[]),
                ("Launch Arranger Cue Marker 4", &[]),
                ("Launch Arranger Cue Marker 5", &[]),
                ("Launch Arranger Cue Marker 6", &[]),
                ("Launch Arranger Cue Marker 7", &[]),
                ("Launch Arranger Cue Marker 8", &[]),
                ("Launch Arranger Cue Marker 9", &[]),
                ("Launch Arranger Cue Marker 10", &[]),
                ("Launch Arranger Cue Marker 11", &[]),
                ("Launch Arranger Cue Marker 12", &[]),
                ("Launch Arranger Cue Marker 13", &[]),
                ("Launch Arranger Cue Marker 14", &[]),
                ("Launch Arranger Cue Marker 15", &[]),
                ("Launch Arranger Cue Marker 16", &[]),
                ("Launch Arranger Cue Marker 17", &[]),
                ("Launch Arranger Cue Marker 18", &[]),
                ("Launch from Beginning of Arrangement", &[]),
                ("Launch from Beginning of Arranger Loop", &[]),
                ("Launch from End of Arrangement", &[]),
                ("Launch from End of Arranger Loop", &[]),
                ("Launch from Playback Start Time", &[]),
                ("Launch Next Cue Marker", &[]),
                ("Launch Previous Cue Marker", &[]),
                ("Toggle Automation Shown For All Tracks", &[]),
                ("Toggle Automation Shown For Selected Tracks", &[]),
                ("Toggle Existing Automation Shown For All Tracks", &[]),
                ("Toggle Existing Automation Shown For Selected Tracks", &[]),
                ("Toggle Large Track Height", &[]),
                ("Zoom Arranger to Fit", &[]),
                ("Zoom Arranger to Fit Selection or All", &[]),
                ("Zoom Arranger to Selection", &[]),
                ("Zoom In Arranger", &[]),
                ("Zoom In Arranger Lane Heights (All Tracks)", &[]),
                ("Zoom In Arranger Lane Heights (Selected Tracks)", &[]),
                ("Zoom Out Arranger", &[]),
                ("Zoom Out Arranger Lane Heights (All Tracks)", &[]),
                ("Zoom Out Arranger Lane Heights (Selected Tracks)", &[]),
            ],
        ),
        (
            "Mixer",
            &[
                ("Mixer Zoom In (All Tracks)", &["Ctrl++", "Ctrl+=", "Numpad +", "Zoom In"]),
                ("Mixer Zoom In (Selected Tracks)", &[]),
                ("Mixer Zoom Out (All Tracks)", &["Ctrl+0", "Ctrl+-", "Numpad -", "Zoom Out"]),
                ("Mixer Zoom Out (Selected Tracks)", &[]),
                ("Toggle Big Meters", &[]),
                ("Toggle Large Clip Height", &[]),
            ],
        ),
        (
            "Detail Editor",
            &[
                ("Horizontally Zoom Detail Editor to Fit Selection or All", &[]),
                ("Zoom Detail Editor to Fit", &[]),
                ("Zoom Detail Editor to Fit Selection or All", &[]),
                ("Zoom Detail Editor to Selection", &[]),
                ("Zoom In Detail Editor", &[]),
                ("Zoom In Detail Editor Lane Heights", &[]),
                ("Zoom Out Detail Editor", &[]),
                ("Zoom Out Detail Editor Lane Heights", &[]),
            ],
        ),
        (
            "Multisample",
            &[
                ("Distribute Key Equally", &[]),
                ("Distribute Select Equally", &[]),
                ("Distribute Velocity Equally", &[]),
                ("Nudge Down", &["Down"]),
                ("Nudge Down (coarse)", &["Shift+Down"]),
                ("Nudge Left", &["Left"]),
                ("Nudge Left (coarse)", &["Shift+Left"]),
                ("Nudge Right", &["Right"]),
                ("Nudge Right (coarse)", &["Shift+Right"]),
                ("Nudge Up", &["Up"]),
                ("Nudge Up (coarse)", &["Shift+Up"]),
            ],
        ),
        (
            "Browser",
            &[
                ("Add Music Location...", &[]),
                ("Add Plug-in Location...", &[]),
                ("Add Sound Content Location...", &[]),
                ("Clear Focused Filter", &["X"]),
                ("Create Collection...", &[]),
                ("Edit Smart Collection", &[]),
                ("Focus Browser File List", &["Ctrl+R", "Down", "Ctrl+Down", "Right"]),
                ("Focus Browser Overview List", &[]),
                ("Focus Browser Search Field", &["S", "Ctrl+Up", "Page Up"]),
                ("Focus Category Column", &[]),
                ("Focus Category Or Creator Column", &["C"]),
                ("Focus Creator Column", &[]),
                ("Focus Device Column", &["D"]),
                ("Focus File Kind Or Type Column", &["F"]),
                ("Focus Filters", &["Ctrl+Up", "Ctrl+Down", "Left", "Ctrl+Left", "Page Up"]),
                ("Focus Location Column", &["L"]),
                ("Focus Tags Column", &["T"]),
                ("Focus Vendor Column", &["V"]),
                ("Remove from all Collections", &["Alt+0", "Alt+Numpad 0"]),
                ("Save Smart Collection...", &[]),
                ("Save Snapshot...", &[]),
                ("Select Everything", &["F1"]),
                ("Select Next Filter Column", &["Ctrl+Alt+Down", "Ctrl+Alt+Right"]),
                ("Select Next Palette Item", &["Ctrl+Alt+Down", "Ctrl+Alt+Right"]),
                ("Select Next Search Source", &[]),
                ("Select Prev Filter Column", &["Ctrl+Alt+Up", "Ctrl+Alt+Left"]),
                ("Select Prev Palette Item", &["Ctrl+Alt+Up", "Ctrl+Alt+Left"]),
                ("Select Previous Search Source", &[]),
                ("Select Quick Source 1", &["F2"]),
                ("Select Quick Source 2", &["F3"]),
                ("Select Quick Source 3", &["F4"]),
                ("Select Quick Source 4", &["F5"]),
                ("Select Quick Source 5", &["F6"]),
                ("Select Quick Source 6", &["F7"]),
                ("Select Quick Source 7", &["F8"]),
                ("Select Quick Source 8", &["F9"]),
                ("Select Quick Source 9", &[]),
                ("Select Quick sub-source 1", &["Ctrl+F1"]),
                ("Select Quick sub-source 2", &["Ctrl+F2"]),
                ("Select Quick sub-source 3", &["Ctrl+F3"]),
                ("Select Quick sub-source 4", &["Ctrl+F4"]),
                ("Select Quick sub-source 5", &["Ctrl+F5"]),
                ("Show Presets for Device", &["Right"]),
                ("Stop Showing Presets For Device", &["Left"]),
                ("Toggle All Sources view", &["Ctrl+0"]),
                ("Toggle Collection 1", &["1", "Numpad 1"]),
                ("Toggle Collection 2", &["2", "Numpad 2"]),
                ("Toggle Collection 3", &["3", "Numpad 3"]),
                ("Toggle Collection 4", &["4", "Numpad 4"]),
                ("Toggle Collection 5", &["5", "Numpad 5"]),
                ("Toggle Collection 6", &["6", "Numpad 6"]),
                ("Toggle Collection 7", &["7", "Numpad 7"]),
                ("Toggle Collection 8", &["8", "Numpad 8"]),
                ("Toggle Collection 9", &["9", "Numpad 9"]),
                ("Toggle Favorite", &["0", "Numpad 0"]),
                ("Toggle Preview Playback of Selected File", &["Right"]),
                ("Toggle Show Favorites", &["*"]),
            ],
        ),
        (
            "Note Editor",
            &[
                ("Toggle Automation Area", &[]),
                ("Toggle Expression Area", &[]),
                ("Toggle Folded Note Lanes", &["F", "Alt+F"]),
                ("Toggle Layer List", &[]),
            ],
        ),
        (
            "Comping",
            &[
                ("Select Next Take", &["Up"]),
                ("Select Previous Take", &["Down"]),
            ],
        ),
    ];

    let act_q = s.shortcuts_action_filter.trim().to_lowercase();
    let key_q = s.shortcuts_key_filter.trim().to_lowercase();

    Frame::NONE
        .fill(DASH_LIST_BG)
        .stroke(Stroke::new(1.0_f32, DASH_SECTION_LINE))
        .inner_margin(4.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ScrollArea::vertical()
                .id_salt("sc_tree_scroll")
                .max_height(310.0)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for (cat_idx, (cat_name, items)) in categories.iter().enumerate() {
                        let filtered: Vec<(&str, &[&str])> = items
                            .iter()
                            .copied()
                            .filter(|(a, keys)| {
                                (act_q.is_empty() || a.to_lowercase().contains(&act_q))
                                    && (key_q.is_empty()
                                        || keys.iter().any(|k| k.to_lowercase().contains(&key_q)))
                            })
                            .collect();
                        if (!act_q.is_empty() || !key_q.is_empty()) && filtered.is_empty() {
                            continue;
                        }

                        let expanded = !act_q.is_empty()
                            || !key_q.is_empty()
                            || s.shortcuts_expanded_cats.iter().any(|c| c == cat_name);
                        let (cat_rect, cat_resp) =
                            ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::click());
                        if cat_resp.hovered() {
                            ui.painter().rect_filled(cat_rect, 0.0, DASH_ROW_HOVER);
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        }
                        let arrow = if expanded { "v" } else { ">" };
                        ui.painter().text(
                            pos2(cat_rect.min.x + 8.0, cat_rect.center().y),
                            Align2::LEFT_CENTER,
                            format!("{arrow}  {cat_name}"),
                            egui::FontId::proportional(11.5),
                            TEXT_PRIMARY,
                        );
                        if cat_resp.clicked() {
                            if expanded {
                                s.shortcuts_expanded_cats.retain(|c| c != cat_name);
                            } else {
                                s.shortcuts_expanded_cats.push((*cat_name).to_string());
                            }
                        }

                        if expanded {
                            for (item_idx, (action, keybinds)) in filtered.iter().enumerate() {
                                let (row_rect, _) = ui.allocate_exact_size(
                                    vec2(ui.available_width(), 22.0),
                                    Sense::hover(),
                                );
                                ui.painter().text(
                                    pos2(row_rect.min.x + 28.0, row_rect.center().y),
                                    Align2::LEFT_CENTER,
                                    *action,
                                    egui::FontId::proportional(11.5),
                                    Color32::from_rgb(0xD6, 0xD6, 0xD6),
                                );
                                // Keycap pills estilo Bitwig
                                let mut kx = row_rect.min.x + 275.0;
                                for keybind in *keybinds {
                                    let galley = ui.painter().layout_no_wrap(
                                        (*keybind).to_string(),
                                        egui::FontId::proportional(10.0),
                                        Color32::WHITE,
                                    );
                                    let cap_w = galley.size().x + 14.0;
                                    if kx + cap_w > row_rect.max.x - 18.0 {
                                        break;
                                    }
                                    let cap_rect = Rect::from_min_size(
                                        pos2(kx, row_rect.center().y - 8.0),
                                        vec2(cap_w, 16.0),
                                    );
                                    ui.painter().rect_filled(
                                        cap_rect,
                                        CornerRadius::same(3),
                                        hex(0x464646),
                                    );
                                    ui.painter().text(
                                        cap_rect.center(),
                                        Align2::CENTER_CENTER,
                                        *keybind,
                                        egui::FontId::proportional(10.0),
                                        Color32::WHITE,
                                    );
                                    kx += cap_w + 4.0;
                                }
                                ui.painter().text(
                                    pos2(kx + 2.0, row_rect.center().y),
                                    Align2::LEFT_CENTER,
                                    "+",
                                    egui::FontId::proportional(11.0),
                                    TEXT_MUTED,
                                );
                                let _ = (cat_idx, item_idx);
                            }
                        }
                    }
                });
        });

    ui.add_space(8.0);
    bitwig_checkbox(
        ui,
        &mut s.map_capslock_note_input,
        "Map computer keyboard note input to Caps Lock key",
        "sc_capslock",
    );
}

// =========================================================================
// HELPERS DE DIBUJO ESTILO BITWIG
// =========================================================================

fn render_section_title(ui: &mut Ui, title: &str) {
    ui.label(
        RichText::new(title)
            .size(14.0)
            .strong()
            .color(Color32::from_rgb(0xE8, 0xE8, 0xE8)),
    );
}

fn render_project_row(
    ui: &mut Ui,
    title: &str,
    subtitle: &str,
    action_label: &str,
    id_salt: (&str, usize),
) -> bool {
    let row_h = 36.0;
    let w = ui.available_width();
    let (row_rect, row_resp) = ui.allocate_exact_size(vec2(w, row_h), Sense::hover());

    if row_resp.hovered() {
        ui.painter().rect_filled(row_rect, CornerRadius::same(3), DASH_ROW_HOVER);
    }

    // Icono de documento / proyecto Bitwig minimalista
    let icon_rect = Rect::from_center_size(
        pos2(row_rect.min.x + 12.0, row_rect.center().y),
        vec2(12.0, 14.0),
    );
    let icon_col = Color32::from_rgb(0xB8, 0xB8, 0xB8);
    ui.painter().rect_filled(icon_rect, CornerRadius::same(1), icon_col);
    ui.painter().line_segment(
        [
            pos2(icon_rect.min.x + 2.5, icon_rect.min.y + 4.5),
            pos2(icon_rect.max.x - 2.5, icon_rect.min.y + 4.5),
        ],
        Stroke::new(1.0_f32, DASH_BG),
    );
    ui.painter().line_segment(
        [
            pos2(icon_rect.min.x + 2.5, icon_rect.min.y + 8.0),
            pos2(icon_rect.max.x - 2.5, icon_rect.min.y + 8.0),
        ],
        Stroke::new(1.0_f32, DASH_BG),
    );

    // Título (y subtítulo sutil si entra)
    let btn_w = 84.0;
    let btn_h = 22.0;
    let btn_rect = Rect::from_center_size(
        pos2(row_rect.max.x - btn_w * 0.5 - 4.0, row_rect.center().y),
        vec2(btn_w, btn_h),
    );

    let text_x = row_rect.min.x + 28.0;
    ui.painter().text(
        pos2(text_x, row_rect.center().y - 5.5),
        Align2::LEFT_CENTER,
        title,
        egui::FontId::proportional(12.0),
        Color32::from_rgb(0xE4, 0xE4, 0xE4),
    );
    ui.painter().text(
        pos2(text_x, row_rect.center().y + 7.5),
        Align2::LEFT_CENTER,
        subtitle,
        egui::FontId::proportional(10.0),
        Color32::from_rgb(0x82, 0x82, 0x82),
    );

    paint_bitwig_button(ui, btn_rect, action_label, id_salt)
}

fn paint_bitwig_button(ui: &mut Ui, rect: Rect, label: &str, id_salt: (&str, usize)) -> bool {
    let resp = ui.interact(rect, ui.id().with(id_salt), Sense::click());
    let fill = if resp.is_pointer_button_down_on() {
        ACTIVE_BG
    } else if resp.hovered() {
        DASH_BTN_HOVER
    } else {
        DASH_BTN_BG
    };

    ui.painter().rect(
        rect,
        CornerRadius::same(3),
        fill,
        Stroke::new(1.0_f32, DASH_BTN_BORDER),
        StrokeKind::Inside,
    );

    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(11.5),
        Color32::from_rgb(0xE4, 0xE4, 0xE4),
    );

    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    resp.clicked()
}

fn paint_bitwig_toggle_button(
    ui: &mut Ui,
    rect: Rect,
    label: &str,
    active: bool,
    id_salt: &str,
) -> bool {
    let resp = ui.interact(rect, ui.id().with(("bw_tog", id_salt)), Sense::click());
    let fill = if active {
        DASH_ORANGE
    } else if resp.hovered() {
        DASH_BTN_HOVER
    } else {
        DASH_BTN_BG
    };
    let text_col = if active {
        Color32::WHITE
    } else {
        Color32::from_rgb(0xE4, 0xE4, 0xE4)
    };
    ui.painter().rect(
        rect,
        CornerRadius::same(3),
        fill,
        Stroke::new(1.0_f32, if active { DASH_ORANGE } else { DASH_BTN_BORDER }),
        StrokeKind::Inside,
    );
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(11.0),
        text_col,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp.clicked()
}

fn render_settings_section(ui: &mut Ui, title: &str, body: impl FnOnce(&mut Ui)) {
    render_settings_section_inner(ui, title, true, body);
}

fn render_settings_section_last(ui: &mut Ui, title: &str, body: impl FnOnce(&mut Ui)) {
    render_settings_section_inner(ui, title, false, body);
}

fn render_settings_section_inner(
    ui: &mut Ui,
    title: &str,
    with_divider: bool,
    body: impl FnOnce(&mut Ui),
) {
    let w = ui.available_width();
    let left_w = 175.0_f32.min(w * 0.32);
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            vec2(left_w, 22.0),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.label(
                    RichText::new(title)
                        .size(11.5)
                        .strong()
                        .color(Color32::from_rgb(0xE0, 0xE0, 0xE0)),
                );
            },
        );
        ui.vertical(|ui| {
            ui.set_width((w - left_w - 8.0).max(120.0));
            body(ui);
        });
    });

    if with_divider {
        ui.add_space(7.0);
        let (sep_rect, _) = ui.allocate_exact_size(vec2(w, 1.0), Sense::hover());
        ui.painter().line_segment(
            [sep_rect.left_center(), sep_rect.right_center()],
            Stroke::new(1.0_f32, DASH_SECTION_LINE),
        );
        ui.add_space(7.0);
    } else {
        ui.add_space(6.0);
    }
}

fn render_sub_row(ui: &mut Ui, label: &str, control: impl FnOnce(&mut Ui)) {
    let w = ui.available_width();
    let label_w = (w * 0.42).clamp(110.0, 185.0);
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(
            vec2(label_w, 24.0),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.label(
                    RichText::new(label)
                        .size(11.5)
                        .color(Color32::from_rgb(0xD2, 0xD2, 0xD2)),
                );
            },
        );
        ui.vertical(|ui| {
            ui.set_width((w - label_w - 8.0).max(100.0));
            control(ui);
        });
    });
    ui.add_space(2.0);
}

fn render_two_col_row(ui: &mut Ui, label: &str, control: impl FnOnce(&mut Ui)) {
    let w = ui.available_width();
    let label_w = 175.0_f32.min(w * 0.32);
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(
            vec2(label_w, 24.0),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.label(
                    RichText::new(label)
                        .size(11.5)
                        .color(Color32::from_rgb(0xD2, 0xD2, 0xD2)),
                );
            },
        );
        ui.vertical(|ui| {
            ui.set_width((w - label_w - 8.0).max(120.0));
            control(ui);
        });
    });
    ui.add_space(3.0);
}

fn bitwig_segmented(ui: &mut Ui, selected: &mut usize, options: &[&str], id_salt: &str) -> bool {
    if options.is_empty() {
        return false;
    }
    let w = ui.available_width().max(60.0);
    let h = 22.0;
    let (rect, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    let seg_w = w / options.len() as f32;
    let mut changed = false;

    ui.painter().rect(
        rect,
        CornerRadius::same(3),
        DASH_BTN_BG,
        Stroke::new(1.0_f32, hex(0x1C1C1C)),
        StrokeKind::Inside,
    );

    for (idx, opt) in options.iter().enumerate() {
        let seg_rect = Rect::from_min_size(
            pos2(rect.min.x + idx as f32 * seg_w, rect.min.y),
            vec2(seg_w, h),
        );
        let resp = ui.interact(seg_rect, ui.id().with(("bw_seg", id_salt, idx)), Sense::click());
        let is_sel = *selected == idx;

        let fill = if is_sel {
            DASH_ORANGE
        } else if resp.hovered() {
            DASH_BTN_HOVER
        } else {
            DASH_BTN_BG
        };
        let cr = CornerRadius {
            nw: if idx == 0 { 3 } else { 0 },
            sw: if idx == 0 { 3 } else { 0 },
            ne: if idx + 1 == options.len() { 3 } else { 0 },
            se: if idx + 1 == options.len() { 3 } else { 0 },
        };
        ui.painter().rect_filled(seg_rect.shrink(0.5), cr, fill);

        if idx > 0 {
            ui.painter().line_segment(
                [pos2(seg_rect.min.x, seg_rect.min.y + 1.0), pos2(seg_rect.min.x, seg_rect.max.y - 1.0)],
                Stroke::new(1.0_f32, hex(0x1C1C1C)),
            );
        }

        ui.painter().text(
            seg_rect.center(),
            Align2::CENTER_CENTER,
            *opt,
            egui::FontId::proportional(11.0),
            if is_sel { Color32::WHITE } else { Color32::from_rgb(0xDC, 0xDC, 0xDC) },
        );

        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if resp.clicked() && *selected != idx {
            *selected = idx;
            changed = true;
        }
    }

    changed
}

fn bitwig_checkbox(ui: &mut Ui, checked: &mut bool, label: &str, id_salt: &str) -> bool {
    let w = ui.available_width().max(60.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 20.0), Sense::click());
    let _ = ui.id().with(("bw_chk", id_salt));
    let center = pos2(rect.min.x + 8.0, rect.center().y);
    let r = 6.5_f32;

    if *checked {
        ui.painter().circle_filled(center, r, DASH_ORANGE);
        // Checkmark oscuro estilo Bitwig
        ui.painter().line_segment(
            [pos2(center.x - 3.2, center.y + 0.2), pos2(center.x - 0.8, center.y + 2.6)],
            Stroke::new(1.6_f32, hex(0x1E1E1E)),
        );
        ui.painter().line_segment(
            [pos2(center.x - 0.8, center.y + 2.6), pos2(center.x + 3.4, center.y - 2.4)],
            Stroke::new(1.6_f32, hex(0x1E1E1E)),
        );
    } else {
        ui.painter().circle(
            center,
            r,
            hex(0x202020),
            Stroke::new(1.0_f32, hex(0x525252)),
        );
    }

    let text_col = if resp.hovered() {
        Color32::WHITE
    } else {
        Color32::from_rgb(0xDC, 0xDC, 0xDC)
    };
    ui.painter().text(
        pos2(rect.min.x + 21.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(11.5),
        text_col,
    );

    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if resp.clicked() {
        *checked = !*checked;
        true
    } else {
        false
    }
}

fn bitwig_dropdown(
    ui: &mut Ui,
    current_label: &str,
    options: &[&str],
    width: f32,
    id_salt: &str,
) -> Option<usize> {
    let popup_id = ui.id().with(("bw_dd_popup", id_salt));
    let (rect, resp) = ui.allocate_exact_size(vec2(width.max(80.0), 22.0), Sense::click());

    let fill = if resp.hovered() { DASH_BTN_HOVER } else { DASH_BTN_BG };
    ui.painter().rect(
        rect,
        CornerRadius::same(3),
        fill,
        Stroke::new(1.0_f32, DASH_BTN_BORDER),
        StrokeKind::Inside,
    );

    ui.painter().text(
        pos2(rect.min.x + 8.0, rect.center().y),
        Align2::LEFT_CENTER,
        current_label,
        egui::FontId::proportional(11.5),
        Color32::from_rgb(0xE8, 0xE8, 0xE8),
    );

    // Triángulo ▾ a la derecha
    let ax = rect.max.x - 11.0;
    let ay = rect.center().y;
    ui.painter().add(egui::Shape::convex_polygon(
        vec![pos2(ax - 3.0, ay - 1.5), pos2(ax + 3.0, ay - 1.5), pos2(ax, ay + 2.5)],
        Color32::from_rgb(0xB0, 0xB0, 0xB0),
        Stroke::NONE,
    ));

    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    let mut is_open = ui.ctx().data(|d| d.get_temp::<bool>(popup_id)).unwrap_or(false);
    if resp.clicked() {
        is_open = !is_open;
        ui.ctx().data_mut(|d| d.insert_temp(popup_id, is_open));
    }

    let mut chosen = None;
    if is_open && !options.is_empty() {
        let area_resp = Area::new(popup_id)
            .order(Order::Tooltip)
            .fixed_pos(pos2(rect.min.x, rect.max.y + 2.0))
            .show(ui.ctx(), |ui| {
                Frame::NONE
                    .fill(hex(0x262626))
                    .stroke(Stroke::new(1.0_f32, hex(0x4C4C4C)))
                    .corner_radius(CornerRadius::same(3))
                    .inner_margin(Margin::symmetric(2, 3))
                    .show(ui, |ui| {
                        ui.set_min_width(rect.width());
                        ui.set_max_width(rect.width());
                        for (idx, opt) in options.iter().enumerate() {
                            let (item_rect, item_resp) = ui.allocate_exact_size(
                                vec2(rect.width() - 4.0, 21.0),
                                Sense::click(),
                            );
                            let is_cur = *opt == current_label;
                            if item_resp.hovered() {
                                ui.painter().rect_filled(item_rect, CornerRadius::same(2), DASH_ORANGE);
                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            } else if is_cur {
                                ui.painter().rect_filled(item_rect, CornerRadius::same(2), hex(0x383838));
                            }
                            ui.painter().text(
                                pos2(item_rect.min.x + 8.0, item_rect.center().y),
                                Align2::LEFT_CENTER,
                                *opt,
                                egui::FontId::proportional(11.5),
                                Color32::WHITE,
                            );
                            if item_resp.clicked() {
                                chosen = Some(idx);
                            }
                        }
                    });
            });
        if chosen.is_some()
            || (!resp.clicked() && area_resp.response.clicked_elsewhere())
        {
            ui.ctx().data_mut(|d| d.insert_temp(popup_id, false));
        }
    }

    chosen
}

fn bitwig_slider_box(
    ui: &mut Ui,
    value: &mut f32,
    min: f32,
    max: f32,
    suffix: &str,
    id_salt: &str,
) {
    let total_w = ui.available_width().max(100.0);
    let box_w = 50.0;
    let slider_w = (total_w - box_w - 6.0).max(40.0);
    ui.horizontal(|ui| {
        let (sl_rect, resp) = ui.allocate_exact_size(vec2(slider_w, 20.0), Sense::click_and_drag());
        ui.painter().rect(
            sl_rect,
            CornerRadius::same(2),
            DASH_SEARCH_BG,
            Stroke::new(1.0_f32, DASH_SEARCH_BORDER),
            StrokeKind::Inside,
        );
        let norm = ((*value - min) / (max - min).max(0.001)).clamp(0.0, 1.0);
        let fill_w = norm * (sl_rect.width() - 2.0);
        if fill_w > 1.0 {
            let fill_rect = Rect::from_min_size(
                pos2(sl_rect.min.x + 1.0, sl_rect.min.y + 1.0),
                vec2(fill_w, sl_rect.height() - 2.0),
            );
            ui.painter().rect_filled(fill_rect, CornerRadius::same(1), hex(0x6E3E14));
        }
        let thumb_x = sl_rect.min.x + 1.0 + fill_w;
        ui.painter().line_segment(
            [pos2(thumb_x, sl_rect.min.y + 1.0), pos2(thumb_x, sl_rect.max.y - 1.0)],
            Stroke::new(2.0_f32, DASH_ORANGE),
        );
        if (resp.clicked() || resp.dragged()) && sl_rect.width() > 2.0 {
            if let Some(pos) = resp.interact_pointer_pos() {
                let t = ((pos.x - sl_rect.min.x) / sl_rect.width()).clamp(0.0, 1.0);
                *value = (min + t * (max - min)).round();
            }
        }
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
        }
        let _ = id_salt;
        bitwig_value_pill(ui, &format!("{}{}", *value as i32, suffix), box_w);
    });
}

fn bitwig_value_pill(ui: &mut Ui, text: &str, width: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 20.0), Sense::hover());
    ui.painter().rect(
        rect,
        CornerRadius::same(2),
        DASH_PILL_BG,
        Stroke::new(1.0_f32, hex(0x888888)),
        StrokeKind::Inside,
    );
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        egui::FontId::proportional(11.0),
        DASH_PILL_TEXT,
    );
}

fn bitwig_path_row(ui: &mut Ui, path: &mut String, id_salt: &str) {
    let w = ui.available_width();
    let btn_w = 24.0;
    ui.horizontal(|ui| {
        let (box_rect, _) = ui.allocate_exact_size(vec2((w - btn_w - 4.0).max(60.0), 22.0), Sense::hover());
        ui.painter().rect_filled(box_rect, CornerRadius::same(2), hex(0x232323));
        ui.painter().text(
            pos2(box_rect.min.x + 8.0, box_rect.center().y),
            Align2::LEFT_CENTER,
            path.as_str(),
            egui::FontId::proportional(11.0),
            Color32::from_rgb(0xB8, 0xB8, 0xB8),
        );
        let (btn_rect, _) = ui.allocate_exact_size(vec2(btn_w, 22.0), Sense::hover());
        if paint_bitwig_button(ui, btn_rect, "...", (id_salt, 0)) {
            if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                *path = folder.display().to_string();
            }
        }
    });
}
