use std::cell::RefCell;
use std::f32::consts::FRAC_PI_4;
use std::rc::Rc;

use leptos::prelude::*;
use web_sys::CanvasRenderingContext2d;

use crate::app::ApplicationContext;
use crate::core::canvas::PointerInput;
use crate::core::render_loop::{request_layers, CONTENT, PREVIEW};
use crate::core::style::ObjectStyle;
use crate::core::workspace::{Workspace, WorkspaceObject};
use crate::math::vector2::Vector2;
use crate::misc::icons;
use crate::whiteboard::objects::{ShapeKind, ShapeObject};
use crate::whiteboard::tools::Tool;

thread_local! {
    static DRAFT: RefCell<Option<ShapeObject>> = const { RefCell::new(None) };
}

pub struct ShapeTool {
    id: &'static str,
    label: &'static str,
    icon: &'static str,
    shortcut: char,
    kind: ShapeKind,
}

pub static LINE: ShapeTool = ShapeTool {
    id: "line",
    label: "Line",
    icon: icons::LINE,
    shortcut: 'l',
    kind: ShapeKind::Line,
};
pub static ARROW: ShapeTool = ShapeTool {
    id: "arrow",
    label: "Arrow",
    icon: icons::ARROW,
    shortcut: 'a',
    kind: ShapeKind::Arrow,
};
pub static DIMENSION: ShapeTool = ShapeTool {
    id: "dimension",
    label: "Measure",
    icon: icons::MEASURE,
    shortcut: 'm',
    kind: ShapeKind::Dimension,
};
pub static RECTANGLE: ShapeTool = ShapeTool {
    id: "rectangle",
    label: "Rectangle",
    icon: icons::RECT,
    shortcut: 'r',
    kind: ShapeKind::Rectangle,
};
pub static ELLIPSE: ShapeTool = ShapeTool {
    id: "ellipse",
    label: "Ellipse",
    icon: icons::ELLIPSE,
    shortcut: 'o',
    kind: ShapeKind::Ellipse,
};
pub static DIAMOND: ShapeTool = ShapeTool {
    id: "diamond",
    label: "Diamond",
    icon: icons::DIAMOND,
    shortcut: 'd',
    kind: ShapeKind::Diamond,
};

fn constrain(kind: ShapeKind, start: Vector2, end: Vector2) -> Vector2 {
    let d = end - start;
    match kind {
        ShapeKind::Line | ShapeKind::Arrow | ShapeKind::Dimension => {
            let step = FRAC_PI_4;
            let snapped = (d.y.atan2(d.x) / step).round() * step;
            let length = d.magnitude();
            start + Vector2::new(snapped.cos() * length, snapped.sin() * length)
        }
        _ => {
            let side = d.x.abs().max(d.y.abs());
            start + Vector2::new(side * d.x.signum(), side * d.y.signum())
        }
    }
}

fn world_point(app: &ApplicationContext, pointer: PointerInput) -> Vector2 {
    let snap = app.state.snap_to_grid.get_untracked();
    app.workspace.with_value(|w| {
        let world = w.screen_to_world(pointer.position());
        if snap { w.snap_to_grid(world) } else { world }
    })
}

impl Tool for ShapeTool {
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
        "crosshair"
    }

    fn on_pointer_down(&self, app: &ApplicationContext, pointer: PointerInput) {
        let start = world_point(app, pointer);
        let state = app.state;
        let filled = !self.kind.is_linear() && state.fill_enabled.get_untracked();
        let style = ObjectStyle {
            color: state.shape_stroke_color.get_untracked(),
            width: state.shape_stroke_width.get_untracked() as f32,
            opacity: (state.opacity.get_untracked() / 100.0) as f32,
            fill: if filled { Some(state.fill_color.get_untracked()) } else { None },
            dash: state.shape_dash.get_untracked(),
            corner_radius: if self.kind == ShapeKind::Rectangle {
                state.corner_radius.get_untracked() as f32
            } else {
                0.0
            },
            fill_pattern: state.fill_pattern.get_untracked(),
            hatch_gap: state.hatch_gap.get_untracked() as f32,
        };
        let shape = ShapeObject::new(self.kind, start, style);
        DRAFT.with(|d| *d.borrow_mut() = Some(shape));
        request_layers(PREVIEW);
    }

    fn on_pointer_move(&self, app: &ApplicationContext, pointer: PointerInput) {
        let mut end = world_point(app, pointer);
        let changed = DRAFT.with(|d| {
            if let Some(shape) = d.borrow_mut().as_mut() {
                if pointer.shift {
                    end = constrain(self.kind, shape.start(), end);
                }
                shape.set_end(end);
                true
            } else {
                false
            }
        });
        if changed {
            request_layers(PREVIEW);
        }
    }

    fn on_pointer_up(&self, app: &ApplicationContext, _pointer: PointerInput) {
        let finished = DRAFT.with(|d| d.borrow_mut().take());
        if let Some(shape) = finished {
            if !shape.is_degenerate() {
                let label = format!("Draw {}", self.label.to_lowercase());
                app.workspace.update_value(|w| w.add_object(Rc::new(shape), label));
            }
            request_layers(CONTENT | PREVIEW);
        }
    }

    fn on_cancel(&self, _app: &ApplicationContext) {
        DRAFT.with(|d| *d.borrow_mut() = None);
        request_layers(PREVIEW);
    }

    fn draw_preview(&self, _app: &ApplicationContext, _ws: &Workspace, ctx: &CanvasRenderingContext2d) {
        DRAFT.with(|d| {
            if let Some(shape) = d.borrow().as_ref() {
                shape.draw(ctx);
            }
        });
    }
}
