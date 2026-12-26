use std::cell::RefCell;
use std::rc::Rc;

use leptos::prelude::*;
use web_sys::CanvasRenderingContext2d;

use crate::app::ApplicationContext;
use crate::core::canvas::PointerInput;
use crate::core::render_loop::{request_layers, CONTENT, PREVIEW};
use crate::core::workspace::{Workspace, WorkspaceObject};
use crate::misc::icons;
use crate::whiteboard::objects::Stroke;
use crate::whiteboard::tools::Tool;

thread_local! {
    static CURRENT: RefCell<Option<Stroke>> = const { RefCell::new(None) };
}

pub struct HighlighterTool;

impl Tool for HighlighterTool {
    fn id(&self) -> &'static str {
        "highlighter"
    }
    fn label(&self) -> &'static str {
        "Highlighter"
    }
    fn icon(&self) -> &'static str {
        icons::HIGHLIGHTER
    }
    fn shortcut(&self) -> Option<char> {
        Some('u')
    }
    fn cursor(&self) -> &'static str {
        "crosshair"
    }

    fn on_pointer_down(&self, app: &ApplicationContext, pointer: PointerInput) {
        let world = app.workspace.with_value(|w| w.screen_to_world(pointer.position()));
        let state = app.state;
        let stroke = Stroke::new(
            state.hl_color.get_untracked(),
            state.hl_width.get_untracked() as f32,
            (state.hl_opacity.get_untracked() / 100.0) as f32,
            world,
        )
        .flat();
        CURRENT.with(|c| *c.borrow_mut() = Some(stroke));
        request_layers(PREVIEW);
    }

    fn on_pointer_move(&self, app: &ApplicationContext, pointer: PointerInput) {
        if !CURRENT.with(|c| c.borrow().is_some()) {
            return;
        }
        let (world, zoom) = app
            .workspace
            .with_value(|w| (w.screen_to_world(pointer.position()), w.zoom()));
        CURRENT.with(|c| {
            if let Some(stroke) = c.borrow_mut().as_mut() {
                stroke.push(world, 0.75 / zoom);
            }
        });
        request_layers(PREVIEW);
    }

    fn on_pointer_up(&self, app: &ApplicationContext, _pointer: PointerInput) {
        let finished = CURRENT.with(|c| c.borrow_mut().take());
        if let Some(stroke) = finished {
            app.workspace.update_value(|w| w.add_object(Rc::new(stroke), "Draw highlight"));
            request_layers(CONTENT | PREVIEW);
        }
    }

    fn on_cancel(&self, _app: &ApplicationContext) {
        CURRENT.with(|c| *c.borrow_mut() = None);
        request_layers(PREVIEW);
    }

    fn draw_preview(&self, _app: &ApplicationContext, _ws: &Workspace, ctx: &CanvasRenderingContext2d) {
        CURRENT.with(|c| {
            if let Some(stroke) = c.borrow().as_ref() {
                stroke.draw(ctx);
            }
        });
    }
}
