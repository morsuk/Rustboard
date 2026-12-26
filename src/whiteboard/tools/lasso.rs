use std::cell::RefCell;

use leptos::prelude::*;
use web_sys::CanvasRenderingContext2d;

use crate::app::ApplicationContext;
use crate::core::canvas::PointerInput;
use crate::core::render_loop::{request_layers, PREVIEW};
use crate::core::workspace::Workspace;
use crate::math::bounding_box::BoundingBox;
use crate::math::vector2::Vector2;
use crate::misc::icons;
use crate::whiteboard::tools::Tool;

struct Lasso {
    points: Vec<Vector2>,
    base: Vec<usize>,
}

thread_local! {
    static CURRENT: RefCell<Option<Lasso>> = const { RefCell::new(None) };
}

fn inside(points: &[Vector2], p: Vector2) -> bool {
    let mut result = false;
    let mut j = points.len() - 1;
    for i in 0..points.len() {
        let (a, b) = (points[i], points[j]);
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            result = !result;
        }
        j = i;
    }
    result
}

pub struct LassoTool;

impl Tool for LassoTool {
    fn id(&self) -> &'static str {
        "lasso"
    }
    fn label(&self) -> &'static str {
        "Lasso"
    }
    fn icon(&self) -> &'static str {
        icons::LASSO
    }
    fn shortcut(&self) -> Option<char> {
        Some('q')
    }
    fn cursor(&self) -> &'static str {
        "crosshair"
    }
    fn shows_selection(&self) -> bool {
        true
    }

    fn on_pointer_down(&self, app: &ApplicationContext, pointer: PointerInput) {
        let additive = pointer.shift || pointer.ctrl;
        let mut start = Vector2::ZERO;
        let mut base = Vec::new();
        app.workspace.update_value(|w| {
            start = w.screen_to_world(pointer.position());
            if additive {
                base = w.selection().to_vec();
            } else {
                w.clear_selection();
            }
        });
        CURRENT.with(|c| *c.borrow_mut() = Some(Lasso { points: vec![start], base }));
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
            if let Some(lasso) = c.borrow_mut().as_mut() {
                if lasso.points.last().map_or(true, |l| l.distance(world) > 3.0 / zoom) {
                    lasso.points.push(world);
                }
            }
        });
        request_layers(PREVIEW);
    }

    fn on_pointer_up(&self, app: &ApplicationContext, _pointer: PointerInput) {
        let Some(lasso) = CURRENT.with(|c| c.borrow_mut().take()) else { return };
        if lasso.points.len() >= 3 {
            app.workspace.update_value(|w| {
                let bounds = lasso
                    .points
                    .iter()
                    .map(|p| BoundingBox::from_vectors(*p, *p))
                    .reduce(|a, b| a.union(b))
                    .unwrap_or_default();
                let mut chosen = lasso.base.clone();
                for index in w.candidates(bounds) {
                    let center = w.objects()[index].bounds().center();
                    if inside(&lasso.points, center) {
                        chosen.push(index);
                    }
                }
                w.select_indices(chosen);
            });
            app.state.active_tool.set("select");
        }
        request_layers(PREVIEW);
    }

    fn on_cancel(&self, _app: &ApplicationContext) {
        CURRENT.with(|c| *c.borrow_mut() = None);
        request_layers(PREVIEW);
    }

    fn draw_preview(&self, _app: &ApplicationContext, ws: &Workspace, ctx: &CanvasRenderingContext2d) {
        CURRENT.with(|c| {
            if let Some(lasso) = c.borrow().as_ref() {
                let zoom = ws.zoom();
                ctx.save();
                ctx.begin_path();
                for (i, p) in lasso.points.iter().enumerate() {
                    if i == 0 {
                        ctx.move_to(p.x as f64, p.y as f64);
                    } else {
                        ctx.line_to(p.x as f64, p.y as f64);
                    }
                }
                ctx.set_fill_style_str("rgba(79, 140, 255, 0.10)");
                ctx.fill();
                ctx.set_stroke_style_str("rgba(79, 140, 255, 0.95)");
                ctx.set_line_width((1.5 / zoom) as f64);
                let dash = (5.0 / zoom) as f64;
                let pattern = js_sys::Array::of2(&wasm_bindgen::JsValue::from_f64(dash), &wasm_bindgen::JsValue::from_f64(dash));
                let _ = ctx.set_line_dash(&pattern);
                ctx.stroke();
                ctx.restore();
            }
        });
    }
}
