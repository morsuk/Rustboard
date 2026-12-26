use std::cell::Cell;
use std::f64::consts::TAU;

use leptos::prelude::*;
use web_sys::CanvasRenderingContext2d;

use crate::app::ApplicationContext;
use crate::core::canvas::PointerInput;
use crate::core::render_loop::{request_layers, CONTENT, PREVIEW};
use crate::core::workspace::Workspace;
use crate::math::vector2::Vector2;
use crate::misc::icons;
use crate::whiteboard::tools::Tool;

thread_local! {
    static ACTIVE: Cell<bool> = const { Cell::new(false) };
    static LAST: Cell<Option<Vector2>> = const { Cell::new(None) };
}

pub struct EraserTool;

impl EraserTool {
    fn erase_to(app: &ApplicationContext, pointer: PointerInput) {
        let size = app.state.eraser_size.get_untracked() as f32;
        let (world, zoom) = app
            .workspace
            .with_value(|w| (w.screen_to_world(pointer.position()), w.zoom()));
        let radius = (size / 2.0) / zoom;
        let from = LAST.with(|last| last.get()).unwrap_or(world);

        let steps = (from.distance(world) / (radius.max(1.0) * 0.5)).ceil().max(1.0) as usize;
        let mut removed = false;
        app.workspace.update_value(|w| {
            for i in 1..=steps {
                let t = i as f32 / steps as f32;
                if w.erase_at(from.lerp(world, t), radius) {
                    removed = true;
                }
            }
        });
        LAST.with(|l| l.set(Some(world)));
        if removed {
            request_layers(CONTENT | PREVIEW);
        }
    }
}

impl Tool for EraserTool {
    fn id(&self) -> &'static str {
        "eraser"
    }
    fn label(&self) -> &'static str {
        "Eraser"
    }
    fn icon(&self) -> &'static str {
        icons::ERASER
    }
    fn shortcut(&self) -> Option<char> {
        Some('e')
    }
    fn cursor(&self) -> &'static str {
        "none"
    }

    fn on_pointer_down(&self, app: &ApplicationContext, pointer: PointerInput) {
        ACTIVE.with(|a| a.set(true));
        LAST.with(|l| l.set(None));
        Self::erase_to(app, pointer);
    }

    fn on_pointer_move(&self, app: &ApplicationContext, pointer: PointerInput) {
        if ACTIVE.with(|a| a.get()) {
            Self::erase_to(app, pointer);
        }
    }

    fn on_pointer_up(&self, _app: &ApplicationContext, _pointer: PointerInput) {
        ACTIVE.with(|a| a.set(false));
        LAST.with(|l| l.set(None));
    }

    fn on_cancel(&self, _app: &ApplicationContext) {
        ACTIVE.with(|a| a.set(false));
        LAST.with(|l| l.set(None));
    }

    fn draw_overlay(&self, app: &ApplicationContext, _ws: &Workspace, ctx: &CanvasRenderingContext2d) {
        let Some(position) = app.state.pointer_position.get_untracked() else { return };
        let radius = app.state.eraser_size.get_untracked() / 2.0;

        ctx.save();
        ctx.begin_path();
        let _ = ctx.arc(position.x as f64, position.y as f64, radius, 0.0, TAU);
        ctx.set_fill_style_str("rgba(255, 255, 255, 0.35)");
        ctx.fill();
        ctx.set_line_width(1.0);
        ctx.set_stroke_style_str("rgba(0, 0, 0, 0.7)");
        ctx.stroke();
        ctx.restore();
    }
}
