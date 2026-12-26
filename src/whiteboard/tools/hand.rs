use leptos::prelude::UpdateValue;
use crate::app::ApplicationContext;
use crate::core::canvas::PointerInput;
use crate::misc::icons;
use crate::whiteboard::tools::Tool;

pub struct HandTool;

impl Tool for HandTool {
    fn id(&self) -> &'static str {
        "hand"
    }
    fn label(&self) -> &'static str {
        "Pan"
    }
    fn icon(&self) -> &'static str {
        icons::HAND
    }
    fn shortcut(&self) -> Option<char> {
        Some('h')
    }
    fn cursor(&self) -> &'static str {
        "grab"
    }

    fn on_pointer_down(&self, app: &ApplicationContext, pointer: PointerInput) {
        app.workspace.update_value(|w| w.begin_pan(pointer.position()));
    }
}
