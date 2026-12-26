use leptos::prelude::*;

use crate::app::ApplicationContext;
use crate::core::canvas::PointerInput;
use crate::core::render_loop::{request_layers, CONTENT, PREVIEW};
use crate::misc::icons;
use crate::whiteboard::tools::Tool;

pub struct BucketTool;

impl Tool for BucketTool {
    fn id(&self) -> &'static str {
        "bucket"
    }
    fn label(&self) -> &'static str {
        "Fill bucket"
    }
    fn icon(&self) -> &'static str {
        icons::BUCKET
    }
    fn shortcut(&self) -> Option<char> {
        Some('g')
    }
    fn cursor(&self) -> &'static str {
        "crosshair"
    }

    fn on_pointer_down(&self, app: &ApplicationContext, pointer: PointerInput) {
        let state = app.state;
        let color = state.fill_color.get_untracked();
        let pattern = state.fill_pattern.get_untracked();
        let gap = state.hatch_gap.get_untracked() as f32;
        let mut changed = false;
        app.workspace.update_value(|w| {
            let world = w.screen_to_world(pointer.position());
            if let Some(index) = w.hit_test(world, 4.0 / w.zoom()) {
                changed = w.restyle_object(index, "Fill", |style, caps| {
                    if caps.fill {
                        style.fill = Some(color);
                        style.fill_pattern = pattern;
                        style.hatch_gap = gap;
                    } else {
                        style.color = color;
                    }
                });
            }
        });
        if changed {
            request_layers(CONTENT | PREVIEW);
        }
    }
}
