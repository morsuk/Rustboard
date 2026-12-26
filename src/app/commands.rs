use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{HtmlAnchorElement, HtmlCanvasElement};

use crate::app::state::{ApplicationContext, Dialog};
use crate::core::render_loop::{CONTENT};
use crate::core::style::ObjectStyle;
use crate::math::vector2::Vector2;
use std::rc::Rc;
use crate::core::color::Color;
use crate::core::workspace::{ObjectRef, Workspace};
use crate::whiteboard::objects::editable::EditableSpec;
use crate::whiteboard::objects::text::{FontFamily, TextSpec};
use crate::whiteboard::objects::{GraphObject, ImageObject, PolygonObject, SolidObject, TextObject};
use crate::core::render_loop::{request_layers, request_redraw, PREVIEW};
use crate::whiteboard::{board, tools};

pub fn select_tool(app: &ApplicationContext, id: &'static str) {
    let previous = app.state.active_tool.get_untracked();
    if previous == id {
        return;
    }
    if let Some(tool) = tools::find(previous) {
        tool.on_cancel(app);
    }
    app.workspace.update_value(|w| w.clear_selection());
    app.state.active_tool.set(id);
    request_redraw();
}

pub fn undo(app: &ApplicationContext) {
    cancel_current_tool(app);
    app.workspace.update_value(|w| {
        w.undo();
    });
    request_redraw();
}

pub fn redo(app: &ApplicationContext) {
    cancel_current_tool(app);
    app.workspace.update_value(|w| {
        w.redo();
    });
    request_redraw();
}

pub fn delete_selection(app: &ApplicationContext) {
    app.workspace.update_value(|w| {
        w.delete_selected();
    });
    request_redraw();
}

pub fn clear_board(app: &ApplicationContext) {
    cancel_current_tool(app);
    app.workspace.update_value(|w| w.clear());
    request_redraw();
}

pub fn new_board(app: &ApplicationContext) {
    let has_content = app.workspace.with_value(|w| !w.is_empty());
    if has_content {
        let confirmed = window()
            .confirm_with_message(&crate::i18n::t("Discard the current board and start a new one?"))
            .unwrap_or(true);
        if !confirmed {
            return;
        }
    }
    cancel_current_tool(app);
    app.workspace.update_value(|w| w.reset());
    board::sync_view_state(app);
    request_redraw();
}

pub fn zoom_in(app: &ApplicationContext) {
    board::zoom_about_center(app, 1.25);
}

pub fn zoom_out(app: &ApplicationContext) {
    board::zoom_about_center(app, 0.8);
}

pub fn reset_view(app: &ApplicationContext) {
    app.workspace.update_value(|w| w.reset_view());
    board::sync_view_state(app);
    request_redraw();
}

pub fn toggle_theme(app: &ApplicationContext) {
    app.state.theme.update(|t| *t = t.toggled());
}

pub fn show_dialog(app: &ApplicationContext, dialog: Dialog) {
    app.state.dialog.set(Some(dialog));
}

pub fn cancel(app: &ApplicationContext) {
    if app.state.dialog.get_untracked().is_some() {
        app.state.dialog.set(None);
        return;
    }
    cancel_current_tool(app);
    app.workspace.update_value(|w| w.clear_selection());
    request_layers(PREVIEW);
}

fn cancel_current_tool(app: &ApplicationContext) {
    board::current_tool(app).on_cancel(app);
}

pub fn export_png(app: &ApplicationContext) {
    let _ = try_export_png(app);
}

fn try_export_png(app: &ApplicationContext) -> Option<()> {
    let (bounds, objects) = app.workspace.with_value(|w| {
        w.content_bounds().map(|b| (b, w.objects().to_vec()))
    })?;

    const MARGIN: f64 = 24.0;
    const MAX_SIDE: f64 = 8192.0;
    let width: f64 = bounds.width() as f64 + MARGIN * 2.0;
    let height: f64 = bounds.height() as f64 + MARGIN * 2.0;
    let scale: f64 = (MAX_SIDE / width.max(height)).min(2.0);

    let canvas: HtmlCanvasElement = document()
        .create_element("canvas")
        .ok()?
        .dyn_into()
        .ok()?;
    canvas.set_width((width * scale).ceil() as u32);
    canvas.set_height((height * scale).ceil() as u32);

    let ctx = canvas
        .get_context("2d")
        .ok()??
        .dyn_into::<web_sys::CanvasRenderingContext2d>()
        .ok()?;
    ctx.set_fill_style_str(&Color::WHITE.to_hex_string());
    ctx.fill_rect(0.0, 0.0, width * scale, height * scale);
    ctx.scale(scale, scale).ok()?;
    ctx.translate(MARGIN - bounds.x0 as f64, MARGIN - bounds.y0 as f64).ok()?;
    for object in &objects {
        object.draw(&ctx);
    }

    let url = canvas.to_data_url_with_type("image/png").ok()?;
    if crate::desktop::save_data_url("whiteboard.png", &url) {
        return Some(());
    }
    let anchor: HtmlAnchorElement = document().create_element("a").ok()?.dyn_into().ok()?;
    anchor.set_href(&url);
    anchor.set_download("whiteboard.png");
    anchor.click();
    Some(())
}

pub fn select_all(app: &ApplicationContext) {
    select_tool(app, "select");
    app.workspace.update_value(|w| w.select_all());
    board::refresh_selection(app);
    request_layers(PREVIEW);
}

pub fn duplicate(app: &ApplicationContext) {
    select_tool(app, "select");
    app.workspace.update_value(|w| w.duplicate_selection());
    board::refresh_selection(app);
    request_redraw();
}

pub fn copy(app: &ApplicationContext) {
    app.workspace.update_value(|w| w.copy_selection());
}

pub fn cut(app: &ApplicationContext) {
    app.workspace.update_value(|w| w.cut_selection());
    board::refresh_selection(app);
    request_redraw();
}

pub fn paste(app: &ApplicationContext) {
    select_tool(app, "select");
    app.workspace.update_value(|w| w.paste());
    board::refresh_selection(app);
    request_redraw();
}

pub fn bring_to_front(app: &ApplicationContext) {
    app.workspace.update_value(|w| w.bring_to_front());
    request_redraw();
}

pub fn send_to_back(app: &ApplicationContext) {
    app.workspace.update_value(|w| w.send_to_back());
    request_redraw();
}

pub fn nudge(app: &ApplicationContext, dx: f32, dy: f32) {
    let mut moved = false;
    app.workspace
        .update_value(|w| moved = w.nudge_selection(Vector2::new(dx, dy)));
    if moved {
        request_layers(CONTENT | PREVIEW);
    }
}

pub fn edit_style(app: &ApplicationContext, edit: impl Fn(&mut ObjectStyle)) {
    let mut changed = false;
    app.workspace.update_value(|w| changed = w.edit_style(edit));
    if changed {
        board::refresh_selection(app);
        request_layers(CONTENT | PREVIEW);
    }
}

pub fn end_edit(app: &ApplicationContext) {
    app.workspace.update_value(|w| w.end_edit());
}

pub fn fit_to_content(app: &ApplicationContext) {
    let size = app.state.canvas_size.get_untracked();
    app.workspace
        .update_value(|w| w.fit_to_content(size.width as f32, size.height as f32));
}

pub fn save_file(app: &ApplicationContext) {
    let bytes = app.workspace.with_value(|w| w.to_binary());
    if crate::desktop::save_bytes("board.wb", &bytes) {
        return;
    }
    crate::media::download_bytes("board.wb", &bytes, "application/octet-stream");
}

pub fn open_file(app: &ApplicationContext) {
    let app = *app;
    let Some(input) = document()
        .create_element("input")
        .ok()
        .and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok())
    else {
        return;
    };
    input.set_type("file");
    input.set_accept(".wb");

    let picked = input.clone();
    let on_change = wasm_bindgen::closure::Closure::<dyn FnMut()>::new(move || {
        let Some(file) = picked.files().and_then(|files| files.get(0)) else { return };
        leptos::task::spawn_local(async move {
            let Ok(buffer) = wasm_bindgen_futures::JsFuture::from(file.array_buffer()).await else { return };
            let bytes = js_sys::Uint8Array::new(&buffer).to_vec();
            let mut loaded = false;
            app.workspace.update_value(|w| {
                loaded = if Workspace::is_binary_board(&bytes) {
                    w.load_binary(&bytes)
                } else {
                    std::str::from_utf8(&bytes).map(|text| w.load_legacy_text(text)).unwrap_or(false)
                };
            });
            if loaded {
                board::refresh_selection(&app);
                board::sync_view_state(&app);
                request_redraw();
            } else {
                let _ = window().alert_with_message(&crate::i18n::t("That file is not a whiteboard file."));
            }
        });
    });
    input.set_onchange(Some(on_change.as_ref().unchecked_ref()));
    on_change.forget();
    input.click();
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HistoryTarget {
    Undo(usize),
    Redo(usize),
}

pub fn jump_history(app: &ApplicationContext, target: HistoryTarget) {
    cancel_current_tool(app);
    app.workspace.update_value(|w| match target {
        HistoryTarget::Undo(steps) => {
            for _ in 0..steps {
                w.undo();
            }
        }
        HistoryTarget::Redo(steps) => {
            for _ in 0..steps {
                w.redo();
            }
        }
    });
    request_redraw();
}

pub fn rotate_selection(app: &ApplicationContext, degrees: f32) {
    let mut done = false;
    app.workspace
        .update_value(|w| done = w.rotate_selection(degrees.to_radians()));
    if done {
        request_redraw();
    }
}

pub fn rotate_cw_90(app: &ApplicationContext) {
    rotate_selection(app, 90.0);
}

pub fn rotate_ccw_90(app: &ApplicationContext) {
    rotate_selection(app, -90.0);
}

pub fn open_polygon_dialog(app: &ApplicationContext) {
    app.state.polygon_editing.set(false);
    show_dialog(app, Dialog::Polygon);
}

pub fn open_solid_dialog(app: &ApplicationContext) {
    app.state.solid_editing.set(false);
    show_dialog(app, Dialog::Solid);
}

pub fn open_graph_dialog(app: &ApplicationContext) {
    app.state.graph_editing.set(false);
    show_dialog(app, Dialog::Graph);
}

pub fn edit_selected(app: &ApplicationContext) {
    let found = app.workspace.with_value(|w| w.selected_editable());
    let Some((_, editable, style)) = found else { return };
    match editable.spec {
        EditableSpec::Polygon(spec) => {
            app.state.polygon_spec.set(spec);
            app.state.polygon_style.set(style);
            app.state.polygon_editing.set(true);
            show_dialog(app, Dialog::Polygon);
        }
        EditableSpec::Solid(spec) => {
            app.state.solid_spec.set(spec);
            app.state.solid_style.set(style);
            app.state.solid_editing.set(true);
            show_dialog(app, Dialog::Solid);
        }
        EditableSpec::Graph(spec) => {
            app.state.graph_spec.set(spec);
            app.state.graph_style.set(style);
            app.state.graph_editing.set(true);
            show_dialog(app, Dialog::Graph);
        }
        EditableSpec::Text(spec) => {
            app.state.text_spec.set(spec);
            app.state.text_style.set(style);
            app.state.text_editing.set(true);
            show_dialog(app, Dialog::Text);
        }
    }
}

fn place_generated(
    app: &ApplicationContext,
    editing: bool,
    add_label: &str,
    edit_label: &str,
    build: impl Fn(Vector2, f32, f32) -> ObjectRef,
) {
    let size = app.state.canvas_size.get_untracked();
    app.state.dialog.set(None);
    select_tool(app, "select");

    app.workspace.update_value(|w| {
        if editing {
            if let Some((index, editable, _)) = w.selected_editable() {
                let bbox = editable.frame.bbox;
                let object = build(bbox.center(), bbox.width().max(bbox.height()), editable.frame.rotation);
                w.replace_object(index, object, edit_label);
                return;
            }
        }
        let center = w.screen_to_world(Vector2::from_f64(size.width / 2.0, size.height / 2.0));
        let max_side = (size.width.min(size.height) as f32 * 0.45 / w.zoom()).clamp(40.0, 900.0);
        w.add_and_select(build(center, max_side, 0.0), add_label);
    });
    board::refresh_selection(app);
    request_redraw();
}

pub fn create_polygon(app: &ApplicationContext) {
    let spec = app.state.polygon_spec.get_untracked();
    let mut style = app.state.polygon_style.get_untracked();
    if let Some(first) = spec.edges.first() {
        style.color = first.color;
        style.dash = first.dash;
    }
    let editing = app.state.polygon_editing.get_untracked();
    place_generated(app, editing, "Add polygon", "Edit polygon", move |center, side, rotation| {
        Rc::new(PolygonObject::placed(spec.clone(), style, center, side).with_rotation(rotation))
    });
}

pub fn create_solid(app: &ApplicationContext) {
    let spec = app.state.solid_spec.get_untracked();
    let style = app.state.solid_style.get_untracked();
    let editing = app.state.solid_editing.get_untracked();
    place_generated(app, editing, "Add 3D shape", "Edit 3D shape", move |center, side, rotation| {
        Rc::new(SolidObject::placed(spec.clone(), style, center, side).with_rotation(rotation))
    });
}

pub fn create_graph(app: &ApplicationContext) {
    let spec = app.state.graph_spec.get_untracked();
    let style = app.state.graph_style.get_untracked();
    let editing = app.state.graph_editing.get_untracked();
    place_generated(app, editing, "Add graph", "Edit graph", move |center, side, rotation| {
        Rc::new(GraphObject::placed(spec.clone(), style, center, side * 1.4).with_rotation(rotation))
    });
}

fn persist_macros(app: &ApplicationContext) {
    let (bytes, info) = app.workspace.with_value(|w| (w.macros_to_bytes(), w.macros_info()));
    crate::store::put("macros", &bytes);
    app.state.macros.set(info);
}

pub fn save_macro(app: &ApplicationContext, slot: usize) {
    let mut saved = false;
    app.workspace.update_value(|w| saved = w.save_macro(slot));
    if saved {
        persist_macros(app);
    }
}

pub fn delete_macro(app: &ApplicationContext, slot: usize) {
    app.workspace.update_value(|w| w.delete_macro(slot));
    persist_macros(app);
}

pub fn rename_macro(app: &ApplicationContext, slot: usize, name: &str) {
    app.workspace.update_value(|w| w.rename_macro(slot, name));
    persist_macros(app);
}

fn paste_macro_at(app: &ApplicationContext, slot: usize, screen: Vector2) {
    let mut pasted = false;
    app.workspace.update_value(|w| {
        let at = w.screen_to_world(screen);
        pasted = w.paste_macro(slot, at);
    });
    if !pasted {
        return;
    }
    if app.state.active_tool.get_untracked() != "select" {
        app.workspace.update_value(|w| w.clear_selection());
    }
    board::refresh_selection(app);
    request_redraw();
}

pub fn paste_macro_at_cursor(app: &ApplicationContext, slot: usize) {
    let size = app.state.canvas_size.get_untracked();
    let screen = app
        .state
        .pointer_position
        .get_untracked()
        .unwrap_or_else(|| Vector2::from_f64(size.width / 2.0, size.height / 2.0));
    paste_macro_at(app, slot, screen);
}

pub fn paste_macro_at_center(app: &ApplicationContext, slot: usize) {
    let size = app.state.canvas_size.get_untracked();
    paste_macro_at(app, slot, Vector2::from_f64(size.width / 2.0, size.height / 2.0));
}

pub fn set_language(app: &ApplicationContext, code: &str) {
    if crate::i18n::set_language(code) {
        app.state.language.set(code.to_string());
    }
}

pub fn download_language_template(_app: &ApplicationContext) {
    if crate::desktop::save_text("language-template.json", crate::i18n::template_json()) {
        return;
    }
    let url = format!(
        "data:application/json;charset=utf-8,{}",
        js_sys::encode_uri_component(crate::i18n::template_json())
    );
    let Some(anchor) = document()
        .create_element("a")
        .ok()
        .and_then(|e| e.dyn_into::<HtmlAnchorElement>().ok())
    else {
        return;
    };
    anchor.set_href(&url);
    anchor.set_download("language-template.json");
    anchor.click();
}

pub fn import_language_pack(app: &ApplicationContext) {
    let app = *app;
    let Some(input) = document()
        .create_element("input")
        .ok()
        .and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok())
    else {
        return;
    };
    input.set_type("file");
    input.set_accept(".json,application/json");

    let picked = input.clone();
    let on_change = wasm_bindgen::closure::Closure::<dyn FnMut()>::new(move || {
        let Some(file) = picked.files().and_then(|files| files.get(0)) else { return };
        leptos::task::spawn_local(async move {
            let Ok(value) = wasm_bindgen_futures::JsFuture::from(file.text()).await else { return };
            let Some(text) = value.as_string() else { return };
            match crate::i18n::import_pack(&text) {
                Ok(code) => {
                    app.state.language_message.set(String::new());
                    set_language(&app, &code);
                }
                Err(error) => {
                    app.state
                        .language_message
                        .set(crate::i18n::tf("Could not read the language pack: {error}", &[("error", error)]));
                }
            }
        });
    });
    input.set_onchange(Some(on_change.as_ref().unchecked_ref()));
    on_change.forget();
    input.click();
}

pub fn open_text_dialog(app: &ApplicationContext, anchor: Option<Vector2>, sticky: bool) {
    let state = app.state;
    state.text_editing.set(false);
    state.text_anchor.set(anchor);
    if sticky {
        state.text_spec.set(TextSpec { size: 22.0, font: FontFamily::Hand, ..TextSpec::default() });
        state.text_style.set(ObjectStyle {
            color: Color::rgb(0x33, 0x33, 0x33),
            fill: Some(Color::rgb(0xff, 0xe0, 0x66)),
            ..ObjectStyle::default()
        });
    } else {
        state.text_spec.update(|s| s.text.clear());
        state.text_style.update(|st| st.fill = None);
    }
    show_dialog(app, Dialog::Text);
}

pub fn create_text(app: &ApplicationContext) {
    let spec = app.state.text_spec.get_untracked();
    if spec.text.trim().is_empty() {
        return;
    }
    let style = app.state.text_style.get_untracked();
    let editing = app.state.text_editing.get_untracked();
    let anchor = app.state.text_anchor.get_untracked();
    let size = app.state.canvas_size.get_untracked();

    app.state.dialog.set(None);
    app.workspace.update_value(|w| {
        if editing {
            if let Some((index, editable, _)) = w.selected_editable() {
                let object = TextObject::placed(spec, style, editable.frame.center(), editable.scale)
                    .with_rotation(editable.frame.rotation);
                w.replace_object(index, Rc::new(object), "Edit text");
            }
            return;
        }
        let at = anchor.unwrap_or_else(|| {
            w.screen_to_world(Vector2::from_f64(size.width / 2.0, size.height / 2.0))
        });
        w.add_object(Rc::new(TextObject::placed(spec, style, at, 1.0)), "Add text");
    });
    board::refresh_selection(app);
    request_redraw();
}

pub const IMAGE_MAX_SIDE: u32 = 2400;

pub fn image_callback(app: ApplicationContext) -> js_sys::Function {
    let closure = wasm_bindgen::closure::Closure::<dyn FnMut(js_sys::Uint8Array, String, u32, u32, f64, f64)>::new(
        move |bytes: js_sys::Uint8Array, mime: String, width: u32, height: u32, x: f64, y: f64| {
            place_image(&app, bytes.to_vec(), mime, width, height, x, y);
        },
    );
    let function = closure.as_ref().unchecked_ref::<js_sys::Function>().clone();
    closure.forget();
    function
}

fn place_image(app: &ApplicationContext, bytes: Vec<u8>, mime: String, width: u32, height: u32, client_x: f64, client_y: f64) {
    let size = app.state.canvas_size.get_untracked();
    let middle = Vector2::from_f64(size.width / 2.0, size.height / 2.0);

    let mut screen = None;
    if client_x.is_finite() && client_y.is_finite() {
        if let Ok(Some(stage)) = document().query_selector(".stage") {
            let rect = stage.get_bounding_client_rect();
            let (x, y) = (client_x - rect.left(), client_y - rect.top());
            if x >= 0.0 && y >= 0.0 && x <= rect.width() && y <= rect.height() {
                screen = Some(Vector2::from_f64(x, y));
            }
        }
    } else {
        screen = app.state.pointer_position.get_untracked();
    }
    let screen = screen.unwrap_or(middle);

    select_tool(app, "select");
    app.workspace.update_value(|w| {
        let center = w.screen_to_world(screen);
        let max_side = (size.width.min(size.height) as f32 * 0.6 / w.zoom()).max(64.0);
        let object = ImageObject::placed(bytes, mime, width, height, center, max_side);
        w.add_and_select(Rc::new(object), "Add image");
    });
    board::refresh_selection(app);
    request_redraw();
}

pub fn insert_image(app: &ApplicationContext) {
    crate::media::pick_images(IMAGE_MAX_SIDE, &image_callback(*app));
}

pub fn paste_event(app: &ApplicationContext, event: &web_sys::Event) -> bool {
    if crate::media::images_from_paste(event, IMAGE_MAX_SIDE, &image_callback(*app)) {
        return true;
    }
    if app.workspace.with_value(|w| w.has_clipboard()) {
        paste(app);
        return true;
    }
    false
}

pub fn drop_event(app: &ApplicationContext, event: &web_sys::Event) -> bool {
    crate::media::images_from_drop(event, IMAGE_MAX_SIDE, &image_callback(*app))
}
