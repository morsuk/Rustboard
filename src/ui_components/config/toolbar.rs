use crate::app::commands;
use crate::app::ApplicationContext;
use crate::misc::icons;
use crate::whiteboard::tools::{self, Tool};

#[derive(Clone, Copy)]
pub struct ToolbarAction {
    pub label: &'static str,
    pub icon: &'static str,
    pub run: fn(&ApplicationContext),
}

impl ToolbarAction {
    pub fn new(label: &'static str, icon: &'static str, run: fn(&ApplicationContext)) -> Self {
        ToolbarAction { label, icon, run }
    }
}

#[derive(Clone, Copy)]
pub enum ToolbarItem {
    Tool(&'static dyn Tool),
    Action(ToolbarAction),
    Separator,
}

impl From<ToolbarAction> for ToolbarItem {
    fn from(action: ToolbarAction) -> Self {
        ToolbarItem::Action(action)
    }
}

fn tool(id: &str) -> ToolbarItem {
    ToolbarItem::Tool(tools::find(id).unwrap_or_else(|| panic!("unknown tool id `{id}`")))
}

pub fn toolbar_items() -> Vec<ToolbarItem> {
    use ToolbarItem::Separator;
    vec![
        tool("select"),
        tool("lasso"),
        tool("hand"),
        Separator,
        tool("marker"),
        tool("highlighter"),
        tool("eraser"),
        Separator,
        tool("text"),
        tool("sticky"),
        Separator,
        tool("picker"),
        tool("bucket"),
        Separator,
        tool("line"),
        tool("arrow"),
        tool("dimension"),
        tool("rectangle"),
        tool("ellipse"),
        tool("diamond"),
        Separator,
        ToolbarAction::new("Polygon generator…", icons::POLYGON, commands::open_polygon_dialog).into(),
        ToolbarAction::new("3D shape generator…", icons::CUBE, commands::open_solid_dialog).into(),
        ToolbarAction::new("Graph…", icons::GRAPH, commands::open_graph_dialog).into(),
        Separator,
        ToolbarAction::new("Undo (Ctrl+Z)", icons::UNDO, commands::undo).into(),
        ToolbarAction::new("Redo (Ctrl+Shift+Z)", icons::REDO, commands::redo).into(),
    ]
}
