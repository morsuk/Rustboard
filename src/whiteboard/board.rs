

use leptos::prelude::*;
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d as Ctx;

use crate::app::ApplicationContext;
use crate::core::canvas::{CanvasSize, DrawingContext, PointerInput};
use crate::core::render_loop::{request_layers, request_redraw, Dirty, ALL, PREVIEW};
use crate::core::workspace::{Handle, Workspace};
use crate::math::bounding_box::BoundingBox;
use crate::math::vector2::Vector2;
use crate::whiteboard::tools::{self, Tool};

const BOARD_BACKGROUND: &str = "#ffffff";
const GRID_COLOR: &str = "rgba(0, 0, 0, 0.08)";
const SELECTION_COLOR: &str = "#4f8cff";

pub fn current_tool(app: &ApplicationContext) -> &'static dyn Tool {
    tools::find(app.state.active_tool.get_untracked()).unwrap_or_else(tools::default_tool)
}


pub fn sync_view_state(app: &ApplicationContext) {
    let zoom = app.workspace.with_value(|w| w.zoom());
    app.state.zoom.set(zoom as f64);
}


pub fn refresh_selection(app: &ApplicationContext) {
    let history_stale = app.workspace.with_value(|w| w.history_revision()) != app.state.history.get_untracked().revision;
    let (info, history) = app.workspace.with_value(|w| {
        (w.selection_info(), if history_stale { Some(w.history_info()) } else { None })
    });
    if app.state.selection.get_untracked() != info {
        app.state.selection.set(info);
    }
    if let Some(history) = history {
        app.state.history.set(history);
    }
}



pub fn pointer_down(app: &ApplicationContext, pointer: PointerInput) {
    app.state.pointer_position.set(Some(pointer.position()));
    match pointer.button {
        // Middle mouse always pans.
        1 => app.workspace.update_value(|w| w.begin_pan(pointer.position())),
        0 => current_tool(app).on_pointer_down(app, pointer),
        _ => {}
    }
    request_layers(PREVIEW);
}

pub fn pointer_move(app: &ApplicationContext, pointer: PointerInput) {
    app.state.pointer_position.set(Some(pointer.position()));

    let panning = app.workspace.with_value(|w| w.is_panning());
    if panning {
        app.workspace.update_value(|w| w.pan_to(pointer.position()));
        request_redraw();
        return;
    }

    current_tool(app).on_pointer_move(app, pointer);

    request_layers(PREVIEW);
}

pub fn pointer_up(app: &ApplicationContext, pointer: PointerInput) {
    app.state.pointer_position.set(Some(pointer.position()));

    let was_panning = app.workspace.with_value(|w| w.is_panning());
    if was_panning {
        app.workspace.update_value(|w| w.end_pan());
    } else {
        current_tool(app).on_pointer_up(app, pointer);
    }
    app.workspace.update_value(|w| w.end_edit());
    request_redraw();
}


pub fn double_click(app: &ApplicationContext, pointer: PointerInput) {
    if app.state.active_tool.get_untracked() != "select" {
        return;
    }
    let mut hit = false;
    app.workspace.update_value(|w| {
        let world = w.screen_to_world(pointer.position());
        let tolerance = 4.0 / w.zoom();
        if let Some(index) = w.hit_test(world, tolerance) {
            w.select_only(index);
            hit = true;
        }
    });
    if hit {
        refresh_selection(app);
        crate::app::commands::edit_selected(app);
    }
    request_layers(PREVIEW);
}

pub fn pointer_leave(app: &ApplicationContext) {
    app.state.pointer_position.set(None);
    request_layers(PREVIEW);
}

pub fn wheel(app: &ApplicationContext, delta_x: f64, delta_y: f64, pointer: PointerInput) {
    if pointer.ctrl {
        let factor = (-delta_y * 0.002).exp() as f32;
        app.workspace.update_value(|w| w.zoom_at(pointer.position(), factor));
        sync_view_state(app);
    } else {
        let (dx, dy) = if pointer.shift && delta_x == 0.0 { (delta_y, 0.0) } else { (delta_x, delta_y) };
        app.workspace
            .update_value(|w| w.pan_by(Vector2::from_f64(-dx, -dy)));
    }
    request_redraw();
}

pub fn zoom_about_center(app: &ApplicationContext, factor: f32) {
    let size = app.state.canvas_size.get_untracked();
    let center = Vector2::from_f64(size.width / 2.0, size.height / 2.0);
    app.workspace.update_value(|w| w.zoom_at(center, factor));
    sync_view_state(app);
    request_redraw();
}


pub fn redraw(drawing_context: &DrawingContext, app: &ApplicationContext, dirty: Dirty, _now: f64) {
    let size = app.state.canvas_size.get_untracked();
    let show_grid = app.state.show_grid.get_untracked();
    let tool = current_tool(app);

    app.workspace.with_value(|ws| {
        if dirty.background() {
            draw_background(drawing_context.back(), size, ws, show_grid);
        }
        if dirty.content() {
            draw_content(drawing_context.main(), size, ws);
        }
        if dirty.preview() {
            draw_preview(drawing_context.preview(), size, ws, app, tool);
        }
    });

    if dirty.content() || dirty.preview() {
        refresh_selection(app);
    }
}

fn draw_background(ctx: &Ctx, size: CanvasSize, ws: &Workspace, show_grid: bool) {
    DrawingContext::use_screen_space(ctx, size);
    ctx.set_fill_style_str(BOARD_BACKGROUND);
    ctx.fill_rect(0.0, 0.0, size.width, size.height);

    if !show_grid {
        return;
    }
    let mut step = (ws.grid_size * ws.zoom()) as f64;
    if step <= 0.0 {
        return;
    }
    while step < 12.0 {
        step *= 2.0;
    }

    ctx.begin_path();
    let mut x = (ws.pan().x as f64).rem_euclid(step);
    while x < size.width {
        ctx.move_to(x, 0.0);
        ctx.line_to(x, size.height);
        x += step;
    }
    let mut y = (ws.pan().y as f64).rem_euclid(step);
    while y < size.height {
        ctx.move_to(0.0, y);
        ctx.line_to(size.width, y);
        y += step;
    }
    ctx.set_line_width(1.0);
    ctx.set_stroke_style_str(GRID_COLOR);
    ctx.stroke();
}

fn draw_content(ctx: &Ctx, size: CanvasSize, ws: &Workspace) {
    DrawingContext::clear(ctx, size);
    DrawingContext::use_world_space(ctx, size, ws.pan(), ws.zoom());

    let view = BoundingBox::from_vectors(
        ws.screen_to_world(Vector2::ZERO),
        ws.screen_to_world(Vector2::from_f64(size.width, size.height)),
    );
    let zoom = ws.zoom();
    for index in ws.candidates(view) {
        let object = &ws.objects()[index];
        let bounds = object.bounds();
        if !bounds.intersects(view) {
            continue;
        }
        if bounds.width() * zoom < 0.8 && bounds.height() * zoom < 0.8 {
            continue;
        }
        object.draw(ctx);
    }
}

fn draw_preview(ctx: &Ctx, size: CanvasSize, ws: &Workspace, app: &ApplicationContext, tool: &dyn Tool) {
    DrawingContext::clear(ctx, size);

    DrawingContext::use_world_space(ctx, size, ws.pan(), ws.zoom());
    if tool.shows_selection() {
        draw_selection(ctx, ws);
    }
    tool.draw_preview(app, ws, ctx);

    DrawingContext::use_screen_space(ctx, size);
    tool.draw_overlay(app, ws, ctx);
    crate::collab::draw_cursors(ctx, ws);
}

fn draw_selection(ctx: &Ctx, ws: &Workspace) {
    let Some(frame) = ws.selection_frame() else { return };
    let zoom = ws.zoom();
    let line = (1.5 / zoom) as f64;

    ctx.save();
    ctx.set_stroke_style_str(SELECTION_COLOR);

    if ws.selection().len() > 1 && ws.selection().len() <= 300 {
        ctx.set_line_width((1.0 / zoom) as f64);
        ctx.set_global_alpha(0.7);
        for index in ws.selection() {
            if let Some(object) = ws.objects().get(*index) {
                let b = object.bounds();
                ctx.stroke_rect(b.x0 as f64, b.y0 as f64, b.width() as f64, b.height() as f64);
            }
        }
        ctx.set_global_alpha(1.0);
    }

    let dash = (5.0 / zoom) as f64;
    let _ = ctx.set_line_dash(&js_sys::Array::of2(&JsValue::from_f64(dash), &JsValue::from_f64(dash)));
    ctx.set_line_width(line);
    ctx.stroke_rect(frame.x0 as f64, frame.y0 as f64, frame.width() as f64, frame.height() as f64);
    let _ = ctx.set_line_dash(&js_sys::Array::new());

    if let Some(knob) = ws.rotate_handle() {
        let top = Vector2::new(knob.x, frame.y0);
        ctx.begin_path();
        ctx.move_to(top.x as f64, top.y as f64);
        ctx.line_to(knob.x as f64, knob.y as f64);
        ctx.stroke();
        ctx.set_fill_style_str(SELECTION_COLOR);
        ctx.begin_path();
        let _ = ctx.arc(knob.x as f64, knob.y as f64, (5.0 / zoom) as f64, 0.0, std::f64::consts::TAU);
        ctx.fill();
        ctx.set_stroke_style_str("#ffffff");
        ctx.set_line_width((1.5 / zoom) as f64);
        ctx.stroke();
        ctx.set_stroke_style_str(SELECTION_COLOR);
        ctx.set_line_width(line);
    }

    let half = (4.0 / zoom) as f64;
    ctx.set_fill_style_str("#ffffff");
    for handle in Handle::ALL {
        let p = handle.position(frame);
        ctx.begin_path();
        ctx.rect(p.x as f64 - half, p.y as f64 - half, half * 2.0, half * 2.0);
        ctx.fill();
        ctx.stroke();
    }
    ctx.restore();
}

pub fn redraw_everything() {
    request_layers(ALL);
}
