use std::cell::RefCell;
use leptos::prelude::{UpdateValue, WithValue};
use web_sys::CanvasRenderingContext2d;

use crate::app::ApplicationContext;
use crate::core::canvas::PointerInput;
use crate::core::render_loop::{request_layers, CONTENT, PREVIEW};
use crate::core::workspace::Workspace;
use crate::math::bounding_box::BoundingBox;
use crate::math::vector2::Vector2;
use crate::misc::icons;
use crate::whiteboard::tools::Tool;

enum Mode {
    Idle,
    Marquee { start: Vector2, base: Vec<usize>, rect: BoundingBox },
    Transforming,
}

thread_local! {
    static MODE: RefCell<Mode> = const { RefCell::new(Mode::Idle) };
}

pub struct SelectTool;

impl Tool for SelectTool {
    fn id(&self) -> &'static str {
        "select"
    }
    fn label(&self) -> &'static str {
        "Select"
    }
    fn icon(&self) -> &'static str {
        icons::POINTER
    }
    fn shortcut(&self) -> Option<char> {
        Some('v')
    }
    fn shows_selection(&self) -> bool {
        true
    }

    fn on_pointer_down(&self, app: &ApplicationContext, pointer: PointerInput) {
        let additive = pointer.shift || pointer.ctrl;
        let mut mode = Mode::Idle;

        app.workspace.update_value(|w| {
            let world = w.screen_to_world(pointer.position());

            if w.begin_rotate_at(world) || w.begin_resize_at(world) {
                mode = Mode::Transforming;
                return;
            }

            let tolerance = 4.0 / w.zoom();
            match w.hit_test(world, tolerance) {
                Some(index) => {
                    if additive {
                        w.toggle_selected(index);
                    } else if !w.is_selected(index) {
                        w.select_only(index);
                    }
                    if w.is_selected(index) {
                        w.begin_move(world);
                        mode = Mode::Transforming;
                    }
                }
                None => {
                    let base = if additive {
                        w.selection().to_vec()
                    } else {
                        w.clear_selection();
                        Vec::new()
                    };
                    mode = Mode::Marquee {
                        start: world,
                        base,
                        rect: BoundingBox::from_vectors(world, world),
                    };
                }
            }
        });

        MODE.with(|m| *m.borrow_mut() = mode);
        request_layers(PREVIEW);
    }

    fn on_pointer_move(&self, app: &ApplicationContext, pointer: PointerInput) {
        let transforming = MODE.with(|m| matches!(&*m.borrow(), Mode::Transforming));
        let world = app.workspace.with_value(|w| w.screen_to_world(pointer.position()));

        if transforming {
            let mut changed = false;
            app.workspace.update_value(|w| changed = w.update_transform(world, pointer.shift));
            if changed {
                request_layers(CONTENT | PREVIEW);
            }
            return;
        }

        let marquee = MODE.with(|m| {
            if let Mode::Marquee { start, base, rect } = &mut *m.borrow_mut() {
                *rect = BoundingBox::from_vectors(*start, world);
                Some((*rect, base.clone()))
            } else {
                None
            }
        });
        if let Some((rect, base)) = marquee {
            app.workspace.update_value(|w| w.select_in_rect(rect, &base));
            request_layers(PREVIEW);
        }
    }

    fn on_pointer_up(&self, app: &ApplicationContext, _pointer: PointerInput) {
        app.workspace.update_value(|w| w.end_transform());
        MODE.with(|m| *m.borrow_mut() = Mode::Idle);
        request_layers(PREVIEW);
    }

    fn on_cancel(&self, app: &ApplicationContext) {
        app.workspace.update_value(|w| {
            w.end_transform();
            w.clear_selection();
        });
        MODE.with(|m| *m.borrow_mut() = Mode::Idle);
        request_layers(PREVIEW);
    }

    fn draw_preview(&self, _app: &ApplicationContext, ws: &Workspace, ctx: &CanvasRenderingContext2d) {
        MODE.with(|m| {
            if let Mode::Marquee { rect, .. } = &*m.borrow() {
                let zoom = ws.zoom();
                ctx.save();
                ctx.set_fill_style_str("rgba(79, 140, 255, 0.14)");
                ctx.fill_rect(rect.x0 as f64, rect.y0 as f64, rect.width() as f64, rect.height() as f64);
                ctx.set_stroke_style_str("rgba(79, 140, 255, 0.9)");
                ctx.set_line_width((1.0 / zoom) as f64);
                ctx.stroke_rect(rect.x0 as f64, rect.y0 as f64, rect.width() as f64, rect.height() as f64);
                ctx.restore();
            }
        });
    }
}

