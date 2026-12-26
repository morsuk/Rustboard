use leptos::prelude::*;

use crate::app::storage;
use crate::collab::{CollabStatus, PeerInfo};
use crate::core::canvas::CanvasSize;
use crate::core::color::Color;
use crate::core::style::{DashStyle, FillPattern, HistoryInfo, MacroInfo, ObjectStyle, SelectionInfo};
use crate::whiteboard::objects::graph::GraphSpec;
use crate::whiteboard::objects::polygon::PolygonSpec;
use crate::whiteboard::objects::solid::SolidSpec;
use crate::whiteboard::objects::text::TextSpec;
use crate::core::workspace::Workspace;
use crate::math::vector2::Vector2;
use crate::misc::theme::Theme;
use crate::whiteboard::tools;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialog {
    Shortcuts,
    About,
    Polygon,
    Solid,
    Graph,
    Share,
    Language,
    Text,
}

#[derive(Clone, Copy)]
pub struct AppState {
    pub theme: RwSignal<Theme>,
    pub language: RwSignal<String>,
    pub language_message: RwSignal<String>,
    pub ui_scale: RwSignal<f64>,
    pub show_toolbar: RwSignal<bool>,
    pub show_inspector: RwSignal<bool>,
    pub dialog: RwSignal<Option<Dialog>>,

    pub canvas_size: RwSignal<CanvasSize>,
    pub pointer_position: RwSignal<Option<Vector2>>,
    pub zoom: RwSignal<f64>,

    pub active_tool: RwSignal<&'static str>,
    pub stroke_color: RwSignal<Color>,
    pub stroke_width: RwSignal<f64>,
    pub opacity: RwSignal<f64>,
    pub fill_enabled: RwSignal<bool>,
    pub fill_color: RwSignal<Color>,
    pub fill_pattern: RwSignal<FillPattern>,
    pub hatch_gap: RwSignal<f64>,
    pub eraser_size: RwSignal<f64>,

    pub shape_stroke_color: RwSignal<Color>,
    pub shape_stroke_width: RwSignal<f64>,
    pub shape_dash: RwSignal<DashStyle>,
    pub corner_radius: RwSignal<f64>,

    pub selection: RwSignal<SelectionInfo>,
    pub history: RwSignal<HistoryInfo>,

    pub macros: RwSignal<Vec<MacroInfo>>,

    pub hl_color: RwSignal<Color>,
    pub hl_width: RwSignal<f64>,
    pub hl_opacity: RwSignal<f64>,

    pub text_spec: RwSignal<TextSpec>,
    pub text_style: RwSignal<ObjectStyle>,
    pub text_editing: RwSignal<bool>,
    pub text_anchor: RwSignal<Option<Vector2>>,

    pub collab_status: RwSignal<CollabStatus>,
    pub collab_message: RwSignal<String>,
    pub collab_link: RwSignal<String>,
    pub collab_room: RwSignal<String>,
    pub collab_peers: RwSignal<Vec<PeerInfo>>,
    pub collab_name: RwSignal<String>,
    pub collab_join_target: RwSignal<Option<String>>,

    pub polygon_spec: RwSignal<PolygonSpec>,
    pub polygon_style: RwSignal<ObjectStyle>,
    pub polygon_editing: RwSignal<bool>,

    pub solid_spec: RwSignal<SolidSpec>,
    pub solid_style: RwSignal<ObjectStyle>,
    pub solid_editing: RwSignal<bool>,

    pub graph_spec: RwSignal<GraphSpec>,
    pub graph_style: RwSignal<ObjectStyle>,
    pub graph_editing: RwSignal<bool>,

    pub show_grid: RwSignal<bool>,
    pub snap_to_grid: RwSignal<bool>,
}

impl AppState {
    pub fn new() -> Self {
        AppState {
            theme: RwSignal::new(storage::get_initial_theme()),
            language: RwSignal::new(crate::i18n::current_code()),
            language_message: RwSignal::new(String::new()),
            ui_scale: RwSignal::new(storage::get_initial_ui_scale()),
            show_toolbar: RwSignal::new(true),
            show_inspector: RwSignal::new(true),
            dialog: RwSignal::new(None),

            canvas_size: RwSignal::new(CanvasSize::default()),
            pointer_position: RwSignal::new(None),
            zoom: RwSignal::new(1.0),

            active_tool: RwSignal::new(tools::DEFAULT_TOOL),
            stroke_color: RwSignal::new(Color::BLACK),
            stroke_width: RwSignal::new(3.0),
            opacity: RwSignal::new(100.0),
            fill_enabled: RwSignal::new(false),
            fill_color: RwSignal::new(Color::rgb(0x4f, 0x8c, 0xff)),
            fill_pattern: RwSignal::new(FillPattern::Solid),
            hatch_gap: RwSignal::new(8.0),
            eraser_size: RwSignal::new(24.0),

            shape_stroke_color: RwSignal::new(Color::rgb(0x19, 0x71, 0xc2)),
            shape_stroke_width: RwSignal::new(2.0),
            shape_dash: RwSignal::new(DashStyle::Solid),
            corner_radius: RwSignal::new(0.0),

            selection: RwSignal::new(SelectionInfo::default()),
            history: RwSignal::new(HistoryInfo::default()),

            hl_color: RwSignal::new(Color::rgb(0xff, 0xe0, 0x3d)),
            hl_width: RwSignal::new(20.0),
            hl_opacity: RwSignal::new(40.0),

            text_spec: RwSignal::new(TextSpec::default()),
            text_style: RwSignal::new(ObjectStyle::default()),
            text_editing: RwSignal::new(false),
            text_anchor: RwSignal::new(None),

            macros: RwSignal::new(Vec::new()),
            collab_status: RwSignal::new(CollabStatus::Offline),
            collab_message: RwSignal::new(String::new()),
            collab_link: RwSignal::new(String::new()),
            collab_room: RwSignal::new(String::new()),
            collab_peers: RwSignal::new(Vec::new()),
            collab_name: RwSignal::new(storage::get_initial_name()),
            collab_join_target: RwSignal::new(None),

            polygon_spec: RwSignal::new(PolygonSpec::default()),
            polygon_style: RwSignal::new(ObjectStyle { width: 2.0, ..ObjectStyle::default() }),
            polygon_editing: RwSignal::new(false),

            solid_spec: RwSignal::new(SolidSpec::default()),
            solid_style: RwSignal::new(ObjectStyle { width: 2.0, ..ObjectStyle::default() }),
            solid_editing: RwSignal::new(false),

            graph_spec: RwSignal::new(GraphSpec::default()),
            graph_style: RwSignal::new(ObjectStyle { width: 1.5, ..ObjectStyle::default() }),
            graph_editing: RwSignal::new(false),

            show_grid: RwSignal::new(true),
            snap_to_grid: RwSignal::new(false),
        }
    }
}

#[derive(Clone, Copy)]
pub struct ApplicationContext {
    pub workspace: StoredValue<Workspace, LocalStorage>,
    pub state: AppState,
}

impl ApplicationContext {
    pub fn provide() -> Self {
        crate::i18n::init();
        let mut workspace = Workspace::new();
        let mut migrated = false;
        if let Some(saved) = storage::load_board() {
            migrated = workspace.load_legacy_text(&saved);
            storage::remove_legacy_board();
        }
        if let Some(saved) = storage::load_macros() {
            workspace.load_macros_legacy_text(&saved);
            storage::remove_legacy_macros();
        }
        let macro_info = workspace.macros_info();
        let context = ApplicationContext {
            workspace: StoredValue::new_local(workspace),
            state: AppState::new(),
        };
        context.state.macros.set(macro_info);
        provide_context(context);

        leptos::task::spawn_local(async move {
            if !migrated {
                if let Some(bytes) = crate::store::get("board").await {
                    if !crate::collab::is_active() {
                        context.workspace.update_value(|w| {
                            if w.is_empty() {
                                w.load_binary(&bytes);
                            }
                        });
                    }
                }
            }
            if let Some(bytes) = crate::store::get("macros").await {
                context.workspace.update_value(|w| w.load_macros_bytes(&bytes));
                let info = context.workspace.with_value(|w| w.macros_info());
                context.state.macros.set(info);
            }
            crate::store::mark_ready();
            crate::whiteboard::board::refresh_selection(&context);
            crate::core::render_loop::request_redraw();
        });
        context
    }
}
