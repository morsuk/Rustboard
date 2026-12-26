use leptos::prelude::*;

use crate::app::ApplicationContext;
use crate::core::canvas::PointerInput;
use crate::misc::icons;
use crate::whiteboard::tools::Tool;

pub struct PickerTool;

impl Tool for PickerTool {
    fn id(&self) -> &'static str {
        "picker"
    }
    fn label(&self) -> &'static str {
        "Eyedropper"
    }
    fn icon(&self) -> &'static str {
        icons::PICKER
    }
    fn shortcut(&self) -> Option<char> {
        Some('i')
    }
    fn cursor(&self) -> &'static str {
        "crosshair"
    }

    fn on_pointer_down(&self, app: &ApplicationContext, pointer: PointerInput) {
        let picked = app.workspace.with_value(|w| {
            let world = w.screen_to_world(pointer.position());
            w.hit_test(world, 4.0 / w.zoom()).map(|i| w.objects()[i].style())
        });
        let Some(style) = picked else { return };
        let state = app.state;
        state.stroke_color.set(style.color);
        state.shape_stroke_color.set(style.color);
        if let Some(fill) = style.fill {
            state.fill_color.set(fill);
            state.fill_enabled.set(true);
            state.fill_pattern.set(style.fill_pattern);
            state.hatch_gap.set(style.hatch_gap as f64);
        }
    }
}
