use crate::app::commands;
use crate::app::state::Dialog;
use crate::app::storage;
use crate::app::ApplicationContext;

#[derive(Clone, Copy)]
pub struct MenuAction {
    pub label: &'static str,
    pub hint: Option<&'static str>,
    pub run: fn(&ApplicationContext),
    /// Shows a check mark while this returns true.
    pub checked: Option<fn(&ApplicationContext) -> bool>,
}

impl MenuAction {
    pub fn new(label: &'static str, run: fn(&ApplicationContext)) -> Self {
        MenuAction { label, hint: None, run, checked: None }
    }

    pub fn hint(mut self, hint: &'static str) -> Self {
        self.hint = Some(hint);
        self
    }

    pub fn checked(mut self, checked: fn(&ApplicationContext) -> bool) -> Self {
        self.checked = Some(checked);
        self
    }
}

#[derive(Clone, Copy)]
pub enum MenuItem {
    Action(MenuAction),
    Separator,
}

impl From<MenuAction> for MenuItem {
    fn from(action: MenuAction) -> Self {
        MenuItem::Action(action)
    }
}

#[derive(Clone)]
pub struct Menu {
    pub label: &'static str,
    pub items: Vec<MenuItem>,
}

fn toggle(signal_instance: leptos::prelude::RwSignal<bool>) {
    use leptos::prelude::*;
    signal_instance.update(|v| *v = !*v);
}

fn set_scale(app: &ApplicationContext, scale: f64) {
    use leptos::prelude::*;
    app.state.ui_scale.set(scale);
    storage::save_ui_scale(scale);
}

fn is_scale(app: &ApplicationContext, scale: f64) -> bool {
    use leptos::prelude::*;
    (app.state.ui_scale.get() - scale).abs() < 0.001
}

pub fn menus() -> Vec<Menu> {
    use leptos::prelude::*;
    use MenuItem::Separator;

    vec![
        Menu {
            label: "File",
            items: vec![
                MenuAction::new("New board", commands::new_board).into(),
                Separator,
                MenuAction::new("Open…", commands::open_file).into(),
                MenuAction::new("Save to file…", commands::save_file).into(),
                MenuAction::new("Export as PNG", commands::export_png).into(),
            ],
        },
        Menu {
            label: "Edit",
            items: vec![
                MenuAction::new("Undo", commands::undo).hint("Ctrl+Z").into(),
                MenuAction::new("Redo", commands::redo).hint("Ctrl+Shift+Z").into(),
                Separator,
                MenuAction::new("Cut", commands::cut).hint("Ctrl+X").into(),
                MenuAction::new("Copy", commands::copy).hint("Ctrl+C").into(),
                MenuAction::new("Paste", commands::paste).hint("Ctrl+V").into(),
                MenuAction::new("Duplicate", commands::duplicate).hint("Ctrl+D").into(),
                Separator,
                MenuAction::new("Select all", commands::select_all).hint("Ctrl+A").into(),
                MenuAction::new("Delete selection", commands::delete_selection).hint("Del").into(),
                MenuAction::new("Clear board", commands::clear_board).into(),
                Separator,
                MenuAction::new("Rotate 90° clockwise", commands::rotate_cw_90).hint(">").into(),
                MenuAction::new("Rotate 90° counter-clockwise", commands::rotate_ccw_90).hint("<").into(),
                MenuAction::new("Bring to front", commands::bring_to_front).hint("]").into(),
                MenuAction::new("Send to back", commands::send_to_back).hint("[").into(),
            ],
        },
        Menu {
            label: "Insert",
            items: vec![
                MenuAction::new("Image…", commands::insert_image).into(),
                Separator,
                MenuAction::new("Polygon generator…", commands::open_polygon_dialog).into(),
                MenuAction::new("3D shape generator…", commands::open_solid_dialog).into(),
                MenuAction::new("Graph…", commands::open_graph_dialog).into(),
            ],
        },
        Menu {
            label: "View",
            items: vec![
                MenuAction::new("Toolbar", |app| toggle(app.state.show_toolbar))
                    .checked(|app| app.state.show_toolbar.get())
                    .into(),
                MenuAction::new("Inspector", |app| toggle(app.state.show_inspector))
                    .checked(|app| app.state.show_inspector.get())
                    .into(),
                Separator,
                MenuAction::new("Show grid", |app| toggle(app.state.show_grid))
                    .checked(|app| app.state.show_grid.get())
                    .into(),
                MenuAction::new("Snap shapes to grid", |app| toggle(app.state.snap_to_grid))
                    .checked(|app| app.state.snap_to_grid.get())
                    .into(),
                Separator,
                MenuAction::new("Zoom in", commands::zoom_in).hint("Ctrl +").into(),
                MenuAction::new("Zoom out", commands::zoom_out).hint("Ctrl −").into(),
                MenuAction::new("Fit to content", commands::fit_to_content).hint("F").into(),
                MenuAction::new("Reset view", commands::reset_view).hint("Ctrl 0").into(),
                Separator,
                MenuAction::new("Interface 100%", |app| set_scale(app, 1.0))
                    .checked(|app| is_scale(app, 1.0))
                    .into(),
                MenuAction::new("Interface 125%", |app| set_scale(app, 1.25))
                    .checked(|app| is_scale(app, 1.25))
                    .into(),
                MenuAction::new("Interface 150%", |app| set_scale(app, 1.5))
                    .checked(|app| is_scale(app, 1.5))
                    .into(),
                MenuAction::new("Interface 175%", |app| set_scale(app, 1.75))
                    .checked(|app| is_scale(app, 1.75))
                    .into(),
                MenuAction::new("Interface 200%", |app| set_scale(app, 2.0))
                    .checked(|app| is_scale(app, 2.0))
                    .into(),
                Separator,
                MenuAction::new("Switch theme", commands::toggle_theme).into(),
            ],
        },
        Menu {
            label: "Help",
            items: vec![
                MenuAction::new("Keyboard shortcuts", |app| commands::show_dialog(app, Dialog::Shortcuts)).into(),
                MenuAction::new("About", |app| commands::show_dialog(app, Dialog::About)).into(),
            ],
        },
    ]
}
