use leptos::prelude::WithValue;
use crate::app::{commands, ApplicationContext};
use crate::core::canvas::PointerInput;
use crate::misc::icons;
use crate::whiteboard::tools::Tool;

pub struct TextTool {
    id: &'static str,
    label: &'static str,
    icon: &'static str,
    shortcut: char,
    sticky: bool,
}

pub static TEXT: TextTool = TextTool { id: "text", label: "Text", icon: icons::TEXT, shortcut: 't', sticky: false };
pub static STICKY: TextTool = TextTool {
    id: "sticky",
    label: "Sticky note",
    icon: icons::STICKY,
    shortcut: 'n',
    sticky: true,
};

impl Tool for TextTool {
    fn id(&self) -> &'static str {
        self.id
    }
    fn label(&self) -> &'static str {
        self.label
    }
    fn icon(&self) -> &'static str {
        self.icon
    }
    fn shortcut(&self) -> Option<char> {
        Some(self.shortcut)
    }
    fn cursor(&self) -> &'static str {
        "text"
    }

    fn on_pointer_down(&self, app: &ApplicationContext, pointer: PointerInput) {
        let world = app.workspace.with_value(|w| w.screen_to_world(pointer.position()));
        commands::open_text_dialog(app, Some(world), self.sticky);
    }
}
