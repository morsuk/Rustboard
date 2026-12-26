use leptos::prelude::*;

use crate::i18n::t;

use crate::app::{ApplicationContext, Dialog};
use crate::ui_components::graph_dialog::{is_wide as graph_wide, GraphDialog};
use crate::ui_components::polygon_dialog::{is_wide, PolygonDialog};
use crate::ui_components::language_dialog::LanguageDialog;
use crate::ui_components::share_dialog::ShareDialog;
use crate::ui_components::text_dialog::TextDialog;
use crate::ui_components::solid_dialog::{is_wide as solid_wide, SolidDialog};
use crate::whiteboard::tools;

fn shortcuts_body() -> AnyView {
    let mut rows: Vec<(String, String)> = tools::all()
        .into_iter()
        .filter_map(|tool| {
            tool.shortcut()
                .map(|key| (key.to_ascii_uppercase().to_string(), t(tool.label())))
        })
        .collect();

    let fixed = [
        ("Ctrl+Z", "Undo"),
        ("Ctrl+Shift+Z / Ctrl+Y", "Redo"),
        ("Ctrl+A", "Select all"),
        ("Ctrl+C / X / V", "Copy / cut / paste"),
        ("Ctrl+V (image on the clipboard)", "Paste an image onto the board"),
        ("Drop image files", "Add images to the board"),
        ("Ctrl+D", "Duplicate"),
        ("Shift+click, drag a box", "Add to selection / box select"),
        ("Arrow keys (+Shift)", "Nudge selection"),
        ("]  /  [", "Bring to front / send to back"),
        ("F", "Fit view to content"),
        ("1 … 9", "Paste macro at the pointer"),
        ("Ctrl+Shift+1 … 9", "Store selection as macro"),
        (",  /  .", "Rotate selection 15° left / right"),
        ("<  /  >", "Rotate selection 90° left / right"),
        ("Shift while rotating", "Snap to 15°"),
        ("Mouse wheel", "Pan"),
        ("Ctrl + wheel / pinch", "Zoom"),
        ("Middle mouse drag", "Pan"),
        ("Ctrl +  /  Ctrl −", "Zoom in / out"),
        ("Ctrl+0", "Reset view"),
        ("Shift (while drawing)", "Constrain shape"),
        ("Delete", "Delete selection"),
        ("Esc", "Cancel"),
    ];
    rows.extend(fixed.iter().map(|(k, d)| (t(k), t(d))));

    rows.into_iter()
        .map(|(key, description)| {
            view! {
                <div class="shortcut-row">
                    <kbd>{key}</kbd>
                    <span>{description}</span>
                </div>
            }
        })
        .collect_view()
        .into_any()
}

fn about_body() -> AnyView {
    view! {
        <p>{t("A whiteboard built with Rust and Leptos.")}</p>
        <p>{t("Draw with the marker, add shapes, polygons, 3D solids and graphs, then select them to move, rotate, resize or restyle. Your board is autosaved in this browser.")}</p>
    }
    .into_any()
}

#[component]
pub fn DialogHost() -> impl IntoView {
    let state = expect_context::<ApplicationContext>().state;

    view! {
        {move || {
            state
                .dialog
                .get()
                .map(|kind| {
                    let (title, body) = match kind {
                        Dialog::Shortcuts => ("Keyboard shortcuts", shortcuts_body()),
                        Dialog::About => ("About", about_body()),
                        Dialog::Polygon => ("Polygon generator", view! { <PolygonDialog/> }.into_any()),
                        Dialog::Solid => ("3D shape generator", view! { <SolidDialog/> }.into_any()),
                        Dialog::Graph => ("Graph", view! { <GraphDialog/> }.into_any()),
                        Dialog::Share => ("Collaborate", view! { <ShareDialog/> }.into_any()),
                        Dialog::Language => ("Language", view! { <LanguageDialog/> }.into_any()),
                        Dialog::Text => ("Text", view! { <TextDialog/> }.into_any()),
                    };
                    view! {
                        <div class="dialog-backdrop" on:click=move |_| state.dialog.set(None)>
                            <div
                                class="dialog"
                                class:wide=move || is_wide(kind) || solid_wide(kind) || graph_wide(kind)
                                role="dialog"
                                aria-modal="true"
                                on:click=|e: web_sys::MouseEvent| e.stop_propagation()
                            >
                                <div class="dialog-head">
                                    <span>{t(title)}</span>
                                    <button
                                        class="icon-btn"
                                        aria-label=t("Close")
                                        on:click=move |_| state.dialog.set(None)
                                    >
                                        "×"
                                    </button>
                                </div>
                                <div class="dialog-body">{body}</div>
                            </div>
                        </div>
                    }
                })
        }}
    }
}
