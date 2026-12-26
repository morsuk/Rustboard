use leptos::html;
use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::HtmlCanvasElement;

use crate::app::{ApplicationContext, AppState};
use crate::core::canvas::{CanvasSize, DrawingContext, PointerInput};
use crate::core::render_loop::{request_redraw, start_render_loop};
use crate::whiteboard::{board, tools};

fn fit(stage: &web_sys::Element, canvases: &[HtmlCanvasElement], state: AppState) {
    let rect = stage.get_bounding_client_rect();
    let dpr = window().device_pixel_ratio();
    let width = rect.width().max(0.0);
    let height = rect.height().max(0.0);

    for canvas in canvases {
        canvas.set_width((width * dpr).round() as u32);
        canvas.set_height((height * dpr).round() as u32);
    }

    let size = CanvasSize { width, height, dpr };
    if state.canvas_size.get_untracked() != size {
        state.canvas_size.set(size);
    }
    request_redraw();
}

#[component]
pub fn BoardCanvas() -> impl IntoView {
    let app = expect_context::<ApplicationContext>();
    let state = app.state;

    let stage_ref = NodeRef::<html::Div>::new();
    let back_ref = NodeRef::<html::Canvas>::new();
    let main_ref = NodeRef::<html::Canvas>::new();
    let preview_ref = NodeRef::<html::Canvas>::new();

    Effect::new(move |_| {
        let (Some(stage), Some(main), Some(back), Some(preview)) =
            (stage_ref.get(), main_ref.get(), back_ref.get(), preview_ref.get())
        else {
            return;
        };

        let canvases = vec![main.clone(), back.clone(), preview.clone()];
        let Some(drawing_context) = DrawingContext::new(main, back, preview) else {
            return;
        };

        let stage: web_sys::Element = stage.unchecked_into();
        fit(&stage, &canvases, state);

        let observed_stage = stage.clone();
        let observed_canvases = canvases.clone();
        let on_resize = Closure::<dyn FnMut(js_sys::Array)>::new(move |_entries: js_sys::Array| {
            fit(&observed_stage, &observed_canvases, state);
        });
        if let Ok(observer) = web_sys::ResizeObserver::new(on_resize.as_ref().unchecked_ref()) {
            observer.observe(&stage);
        }
        on_resize.forget();

        start_render_loop(drawing_context, app);
    });

    let on_pointer_down = move |e: web_sys::PointerEvent| {
        e.prevent_default();
        if let Some(canvas) = preview_ref.get() {
            let _ = canvas.set_pointer_capture(e.pointer_id());
        }
        board::pointer_down(&app, PointerInput::from_event(&e));
    };
    let on_pointer_move = move |e: web_sys::PointerEvent| {
        board::pointer_move(&app, PointerInput::from_event(&e));
    };
    let on_pointer_up = move |e: web_sys::PointerEvent| {
        if let Some(canvas) = preview_ref.get() {
            let _ = canvas.release_pointer_capture(e.pointer_id());
        }
        board::pointer_up(&app, PointerInput::from_event(&e));
    };
    let on_wheel = move |e: web_sys::WheelEvent| {
        e.prevent_default();
        board::wheel(&app, e.delta_x(), e.delta_y(), PointerInput::from_wheel(&e));
    };

    view! {
        <div
            class="stage"
            node_ref=stage_ref
            style:cursor=move || tools::cursor_for(state.active_tool.get()).to_string()
        >
            <canvas class="layer passive" node_ref=back_ref></canvas>
            <canvas class="layer passive" node_ref=main_ref></canvas>
            <canvas
                class="layer interactive"
                node_ref=preview_ref
                on:pointerdown=on_pointer_down
                on:pointermove=on_pointer_move
                on:pointerup=on_pointer_up
                on:pointercancel=on_pointer_up
                on:pointerleave=move |_| board::pointer_leave(&app)
                on:dblclick=move |e: web_sys::MouseEvent| {
                    let rect_x = e.offset_x() as f64;
                    let rect_y = e.offset_y() as f64;
                    board::double_click(
                        &app,
                        PointerInput { x: rect_x, y: rect_y, pressure: 0.0, button: 0, shift: false, ctrl: false, alt: false },
                    );
                }
                on:wheel=on_wheel
                on:contextmenu=|e: web_sys::MouseEvent| e.prevent_default()
            ></canvas>
        </div>
    }
}
