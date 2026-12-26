use std::cell::{Cell, RefCell};
use std::rc::Rc;

use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

use crate::app::ApplicationContext;
use crate::core::canvas::DrawingContext;
use crate::whiteboard::board;

pub const BACKGROUND: u8 = 0b001;
pub const CONTENT: u8 = 0b010;
pub const PREVIEW: u8 = 0b100;
pub const ALL: u8 = BACKGROUND | CONTENT | PREVIEW;

const AUTOSAVE_DELAY_MS: f64 = 800.0;

thread_local! {
    static DIRTY: Cell<u8> = const { Cell::new(ALL) };
    static LAST_FRAME: Cell<f64> = const { Cell::new(0.0) };
    static SAVE_AT: Cell<Option<f64>> = const { Cell::new(None) };
}

#[derive(Clone, Copy)]
pub struct Dirty(u8);

impl Dirty {
    pub fn any(self) -> bool {
        self.0 != 0
    }
    pub fn background(self) -> bool {
        self.0 & BACKGROUND != 0
    }
    pub fn content(self) -> bool {
        self.0 & CONTENT != 0
    }
    pub fn preview(self) -> bool {
        self.0 & PREVIEW != 0
    }
}

pub fn request_redraw() {
    request_layers(ALL);
}

pub fn request_layers(mask: u8) {
    DIRTY.with(|d| d.set(d.get() | mask));
}

pub fn take_dirty() -> Dirty {
    Dirty(DIRTY.with(|d| d.replace(0)))
}

fn request_frame(callback: &Closure<dyn FnMut(f64)>) {
    let _ = window().request_animation_frame(callback.as_ref().unchecked_ref());
}

pub fn start_render_loop(drawing_context: DrawingContext, app: ApplicationContext) {
    let slot: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));
    let next = slot.clone();

    *slot.borrow_mut() = Some(Closure::new(move |now: f64| {
        let previous = LAST_FRAME.with(|l| l.replace(now));
        let dt = if previous > 0.0 { (now - previous).clamp(1.0, 50.0) } else { 16.0 };
        let mut animating = false;
        app.workspace.update_value(|w| animating = w.step_animation(dt));
        if animating {
            let zoom = app.workspace.with_value(|w| w.zoom());
            app.state.zoom.set(zoom as f64);
            request_redraw();
        }

        let dirty = take_dirty();

        crate::collab::tick(&app, now, dirty.content());

        if dirty.content() && !crate::collab::is_guest() {
            let count = app.workspace.with_value(|w| w.objects().len()) as f64;
            let delay = (AUTOSAVE_DELAY_MS + count / 5.0).min(8000.0);
            SAVE_AT.with(|s| s.set(Some(now + delay)));
        }
        if SAVE_AT.with(|s| s.get()).is_some_and(|at| now >= at) {
            SAVE_AT.with(|s| s.set(None));
            if crate::store::is_ready() {
                let bytes = app.workspace.with_value(|w| w.to_binary());
                crate::store::put("board", &bytes);
            }
        }

        if dirty.any() {
            let size = app.state.canvas_size.get_untracked();
            if size.width > 0.0 && size.height > 0.0 {
                board::redraw(&drawing_context, &app, dirty, now);
            } else {
                request_redraw();
            }
        }
        if let Some(callback) = next.borrow().as_ref() {
            request_frame(callback);
        }
    }));

    if let Some(callback) = slot.borrow().as_ref() {
        request_frame(callback);
    }

    std::mem::forget(slot);
}
