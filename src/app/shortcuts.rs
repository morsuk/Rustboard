use leptos::ev;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::app::commands;
use crate::app::state::ApplicationContext;
use crate::whiteboard::tools;

thread_local! {
    static PASTE_SEEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub fn install(app: ApplicationContext) {
    let _ = window_event_listener(ev::keydown, move |event: web_sys::KeyboardEvent| {
        handle(&app, &event);
    });

    let _ = window_event_listener_untyped("paste", move |event: web_sys::Event| {
        PASTE_SEEN.with(|p| p.set(true));
        if target_is_typing(&event) {
            return;
        }
        if commands::paste_event(&app, &event) {
            event.prevent_default();
        }
    });

    let _ = window_event_listener_untyped("dragover", move |event: web_sys::Event| event.prevent_default());
    let _ = window_event_listener_untyped("drop", move |event: web_sys::Event| {
        if commands::drop_event(&app, &event) {
            event.prevent_default();
        }
    });

    let _ = window_event_listener(ev::keyup, move |_event: web_sys::KeyboardEvent| {
        commands::end_edit(&app);
    });
}

fn is_typing(event: &web_sys::KeyboardEvent) -> bool {
    target_is_typing(event)
}

fn target_is_typing(event: &web_sys::Event) -> bool {
    let Some(element) = event
        .target()
        .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
    else {
        return false;
    };
    match element.tag_name().as_str() {
        "TEXTAREA" | "SELECT" => true,
        "INPUT" => matches!(
            element.get_attribute("type").unwrap_or_default().as_str(),
            "" | "text" | "search" | "number" | "email" | "url" | "password" | "tel"
        ),
        _ => false,
    }
}

fn handle(app: &ApplicationContext, event: &web_sys::KeyboardEvent) {
    if event.key() == "Escape" {
        commands::cancel(app);
        return;
    }
    if is_typing(event) || event.is_composing() {
        return;
    }

    let key = event.key();
    let modifier = event.ctrl_key() || event.meta_key();

    if modifier && event.shift_key() {
        if let Some(slot) = macro_slot(&event.code().replace("Digit", "")) {
            commands::save_macro(app, slot);
            event.prevent_default();
            return;
        }
    }

    if modifier {
        let handled = match key.to_lowercase().as_str() {
            "z" if event.shift_key() => {
                commands::redo(app);
                true
            }
            "z" => {
                commands::undo(app);
                true
            }
            "y" => {
                commands::redo(app);
                true
            }
            "v" => {
                PASTE_SEEN.with(|p| p.set(false));
                let app = *app;
                set_timeout(
                    move || {
                        let seen = PASTE_SEEN.with(|p| p.get());
                        if !seen && app.workspace.with_value(|w| w.has_clipboard()) {
                            commands::paste(&app);
                        }
                    },
                    std::time::Duration::from_millis(200),
                );
                false
            }
            "a" => {
                commands::select_all(app);
                true
            }
            "d" => {
                commands::duplicate(app);
                true
            }
            "c" => {
                commands::copy(app);
                true
            }
            "x" => {
                commands::cut(app);
                true
            }
            "0" => {
                commands::reset_view(app);
                true
            }
            "+" | "=" => {
                commands::zoom_in(app);
                true
            }
            "-" => {
                commands::zoom_out(app);
                true
            }
            _ => false,
        };
        if handled {
            event.prevent_default();
        }
        return;
    }

    if event.alt_key() {
        return;
    }

    if !event.shift_key() {
        if let Some(slot) = macro_slot(&key) {
            commands::paste_macro_at_cursor(app, slot);
            event.prevent_default();
            return;
        }
    }

    let step = if event.shift_key() { 10.0 } else { 1.0 };
    let nudge = match key.as_str() {
        "ArrowLeft" => Some((-step, 0.0)),
        "ArrowRight" => Some((step, 0.0)),
        "ArrowUp" => Some((0.0, -step)),
        "ArrowDown" => Some((0.0, step)),
        _ => None,
    };
    if let Some((dx, dy)) = nudge {
        commands::nudge(app, dx, dy);
        event.prevent_default();
        return;
    }

    match key.as_str() {
        "]" => {
            commands::bring_to_front(app);
            return;
        }
        "[" => {
            commands::send_to_back(app);
            return;
        }
        "f" | "F" => {
            commands::fit_to_content(app);
            return;
        }
        "." => {
            commands::rotate_selection(app, 15.0);
            return;
        }
        "," => {
            commands::rotate_selection(app, -15.0);
            return;
        }
        ">" => {
            commands::rotate_cw_90(app);
            return;
        }
        "<" => {
            commands::rotate_ccw_90(app);
            return;
        }
        _ => {}
    }

    if key == "Delete" || key == "Backspace" {
        commands::delete_selection(app);
        event.prevent_default();
        return;
    }

    let mut chars = key.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        let tool = tools::all()
            .into_iter()
            .find(|t| t.shortcut().is_some_and(|s| s.eq_ignore_ascii_case(&c)));
        if let Some(tool) = tool {
            commands::select_tool(app, tool.id());
        }
    }
}

fn macro_slot(key: &str) -> Option<usize> {
    match key {
        "1" => Some(0),
        "2" => Some(1),
        "3" => Some(2),
        "4" => Some(3),
        "5" => Some(4),
        "6" => Some(5),
        "7" => Some(6),
        "8" => Some(7),
        "9" => Some(8),
        "0" => Some(9),
        _ => None,
    }
}
