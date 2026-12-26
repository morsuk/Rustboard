pub mod bucket;
pub mod eraser;
pub mod hand;
pub mod highlighter;
pub mod lasso;
pub mod marker;
pub mod picker;
pub mod select;
pub mod shapes;
pub mod text_tool;

use web_sys::CanvasRenderingContext2d;

use crate::app::ApplicationContext;
use crate::core::canvas::PointerInput;
use crate::core::workspace::Workspace;

pub const DEFAULT_TOOL: &str = "marker";

pub trait Tool {
    fn id(&self) -> &'static str;
    fn label(&self) -> &'static str;
    fn icon(&self) -> &'static str;
    fn shortcut(&self) -> Option<char> {
        None
    }
    fn cursor(&self) -> &'static str {
        "default"
    }
    fn shows_selection(&self) -> bool {
        false
    }

    fn on_pointer_down(&self, _app: &ApplicationContext, _pointer: PointerInput) {}
    fn on_pointer_move(&self, _app: &ApplicationContext, _pointer: PointerInput) {}
    fn on_pointer_up(&self, _app: &ApplicationContext, _pointer: PointerInput) {}
    fn on_cancel(&self, _app: &ApplicationContext) {}

    fn draw_preview(&self, _app: &ApplicationContext, _ws: &Workspace, _ctx: &CanvasRenderingContext2d) {}
    fn draw_overlay(&self, _app: &ApplicationContext, _ws: &Workspace, _ctx: &CanvasRenderingContext2d) {}
}

/// Every tool, in registry order.
pub fn all() -> Vec<&'static dyn Tool> {
    let list: [&'static dyn Tool; 16] = [
        &select::SelectTool,
        &lasso::LassoTool,
        &hand::HandTool,
        &marker::MarkerTool,
        &highlighter::HighlighterTool,
        &eraser::EraserTool,
        &text_tool::TEXT,
        &text_tool::STICKY,
        &picker::PickerTool,
        &bucket::BucketTool,
        &shapes::LINE,
        &shapes::ARROW,
        &shapes::DIMENSION,
        &shapes::RECTANGLE,
        &shapes::ELLIPSE,
        &shapes::DIAMOND,
    ];
    list.to_vec()
}

pub fn find(id: &str) -> Option<&'static dyn Tool> {
    all().into_iter().find(|tool| tool.id() == id)
}

pub fn default_tool() -> &'static dyn Tool {
    find(DEFAULT_TOOL).unwrap_or_else(|| all()[0])
}

pub fn cursor_for(id: &str) -> &'static str {
    find(id).map(|t| t.cursor()).unwrap_or("default")
}
