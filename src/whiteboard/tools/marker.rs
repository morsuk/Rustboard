use std::cell::RefCell;
use std::rc::Rc;

use leptos::prelude::*;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::CanvasRenderingContext2d;

use crate::app::ApplicationContext;
use crate::core::canvas::PointerInput;
use crate::core::color::Color;
use crate::core::render_loop::{request_layers, CONTENT, PREVIEW};
use crate::core::style::{DashStyle, FillPattern, ObjectStyle};
use crate::core::workspace::{Workspace, WorkspaceObject};
use crate::math::vector2::Vector2;
use crate::misc::icons;
use crate::whiteboard::objects::{ShapeKind, ShapeObject, Stroke};
use crate::whiteboard::tools::Tool;

const HOLD_DURATION_MS: f64 = 450.0;
const MIN_LINE_LENGTH: f32 = 20.0;
const JITTER_TOLERANCE: f32 = 3.0;
const MAX_DEVIATION_RATIO: f32 = 0.08;

struct ActiveMarker {
    stroke: Stroke,
    points: Vec<Vector2>,
    style: ObjectStyle,
    last_move_ms: f64,
    hold_generation: u64,
    snapped_line: Option<ShapeObject>,
}

thread_local! {
    static CURRENT: RefCell<Option<ActiveMarker>> = const { RefCell::new(None) };
    static GENERATION: RefCell<u64> = const { RefCell::new(0) };
}

fn now_ms() -> f64 {
    js_sys::Date::now()
}

fn next_generation() -> u64 {
    GENERATION.with(|g| {
        let mut val = g.borrow_mut();
        *val += 1;
        *val
    })
}

fn make_style(color: Color, width: f32, opacity: f32) -> ObjectStyle {
    ObjectStyle {
        color,
        width,
        opacity,
        fill: None,
        dash: DashStyle::from_id("solid"),
        corner_radius: 0.0,
        fill_pattern: FillPattern::Solid,
        hatch_gap: 8.0,
    }
}

fn point_to_segment_distance(p: Vector2, a: Vector2, b: Vector2) -> f32 {
    let ab = b - a;
    let len_sq = ab.x * ab.x + ab.y * ab.y;
    if len_sq <= f32::EPSILON {
        return p.distance(a);
    }
    let ap = p - a;
    let t = ((ap.x * ab.x + ap.y * ab.y) / len_sq).clamp(0.0, 1.0);
    let proj = Vector2::new(a.x + ab.x * t, a.y + ab.y * t);
    p.distance(proj)
}

fn try_build_straight_line(points: &[Vector2], style: ObjectStyle) -> Option<ShapeObject> {
    let &start = points.first()?;
    let &end = points.last()?;
    let length = start.distance(end);
    if length < MIN_LINE_LENGTH || points.len() < 3 {
        return None;
    }

    let max_deviation = points[1..points.len() - 1]
        .iter()
        .map(|&pt| point_to_segment_distance(pt, start, end))
        .fold(0.0f32, f32::max);

    if max_deviation / length <= MAX_DEVIATION_RATIO {
        let mut line = ShapeObject::new(ShapeKind::Line, start, style);
        line.set_end(end);
        if !line.is_degenerate() {
            return Some(line);
        }
    }
    None
}

fn evaluate_hold_snap(active: &mut ActiveMarker, current_ms: f64) -> bool {
    if current_ms - active.last_move_ms < HOLD_DURATION_MS {
        return false;
    }

    if active.snapped_line.is_some() {
        return false;
    }

    if let Some(line) = try_build_straight_line(&active.points, active.style) {
        active.snapped_line = Some(line);
        return true;
    }

    false
}

fn schedule_hold_check(generation: u64) {
    let Some(window) = web_sys::window() else {
        return;
    };

    let cb = Closure::once(move || {
        let should_redraw = CURRENT.with(|c| {
            let mut opt = c.borrow_mut();
            let Some(active) = opt.as_mut() else {
                return false;
            };

            if active.hold_generation != generation {
                return false;
            }

            evaluate_hold_snap(active, now_ms())
        });

        if should_redraw {
            request_layers(PREVIEW);
        }
    });

    let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
        cb.as_ref().unchecked_ref(),
        HOLD_DURATION_MS as i32 + 10,
    );

    cb.forget();
}

pub struct MarkerTool;

impl Tool for MarkerTool {
    fn id(&self) -> &'static str {
        "marker"
    }
    fn label(&self) -> &'static str {
        "Marker"
    }
    fn icon(&self) -> &'static str {
        icons::PEN
    }
    fn shortcut(&self) -> Option<char> {
        Some('b')
    }
    fn cursor(&self) -> &'static str {
        "crosshair"
    }

    fn on_pointer_down(&self, app: &ApplicationContext, pointer: PointerInput) {
        let world = app.workspace.with_value(|w| w.screen_to_world(pointer.position()));
        let state = app.state;
        let color = state.stroke_color.get_untracked();
        let width = state.stroke_width.get_untracked() as f32;
        let opacity = (state.opacity.get_untracked() / 100.0) as f32;
        let style = make_style(color, width, opacity);
        let stroke = Stroke::new(color, width, opacity, world);
        let generation = next_generation();

        CURRENT.with(|c| {
            *c.borrow_mut() = Some(ActiveMarker {
                stroke,
                points: vec![world],
                style,
                last_move_ms: now_ms(),
                hold_generation: generation,
                snapped_line: None,
            });
        });
        schedule_hold_check(generation);
        request_layers(PREVIEW);
    }

    fn on_pointer_move(&self, app: &ApplicationContext, pointer: PointerInput) {
        let active_exists = CURRENT.with(|c| c.borrow().is_some());
        if !active_exists {
            return;
        }
        let (world, zoom) = app
            .workspace
            .with_value(|w| (w.screen_to_world(pointer.position()), w.zoom()));
        let current_ms = now_ms();

        let next_gen = CURRENT.with(|c| {
            let mut opt = c.borrow_mut();
            let Some(active) = opt.as_mut() else {
                return None;
            };

            let moved_meaningfully = active
                .points
                .last()
                .map(|&last| last.distance(world) > JITTER_TOLERANCE)
                .unwrap_or(true);

            active.stroke.push(world, 0.75 / zoom);

            if moved_meaningfully {
                active.points.push(world);
                active.last_move_ms = current_ms;
                let gen = next_generation();
                active.hold_generation = gen;

                if let Some(start) = active.points.first().copied() {
                    let candidate_points = vec![start, world];
                    if active.snapped_line.is_some() {
                        if let Some(line) = try_build_straight_line(&candidate_points, active.style) {
                            active.snapped_line = Some(line);
                        } else {
                            active.snapped_line = None;
                        }
                    }
                }
                Some(gen)
            } else {
                evaluate_hold_snap(active, current_ms);
                None
            }
        });

        if let Some(gen) = next_gen {
            schedule_hold_check(gen);
        }
        request_layers(PREVIEW);
    }

    fn on_pointer_up(&self, app: &ApplicationContext, _pointer: PointerInput) {
        let finished = CURRENT.with(|c| c.borrow_mut().take());
        if let Some(mut active) = finished {
            if active.snapped_line.is_none() {
                evaluate_hold_snap(&mut active, now_ms());
            }

            if let Some(line) = active.snapped_line {
                app.workspace
                    .update_value(|w| w.add_object(Rc::new(line), "Draw straight line"));
            } else {
                app.workspace
                    .update_value(|w| w.add_object(Rc::new(active.stroke), "Draw stroke"));
            }
            request_layers(CONTENT | PREVIEW);
        }
    }

    fn on_cancel(&self, _app: &ApplicationContext) {
        next_generation();
        CURRENT.with(|c| *c.borrow_mut() = None);
        request_layers(PREVIEW);
    }

    fn draw_preview(
        &self,
        _app: &ApplicationContext,
        _ws: &Workspace,
        ctx: &CanvasRenderingContext2d,
    ) {
        CURRENT.with(|c| {
            if let Some(active) = c.borrow().as_ref() {
                if let Some(line) = active.snapped_line.as_ref() {
                    line.draw(ctx);
                } else {
                    active.stroke.draw(ctx);
                }
            }
        });
    }
}