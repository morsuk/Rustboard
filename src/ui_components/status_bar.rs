use leptos::prelude::*;

use crate::i18n::t;

use crate::app::{commands, ApplicationContext};
use crate::misc::icons;
use crate::ui_components::icon::Icon;

/// Pointer position (in world units) plus zoom controls, bottom-left of the canvas.
#[component]
pub fn StatusBar() -> impl IntoView {
    let app = expect_context::<ApplicationContext>();
    let state = app.state;

    let coordinates = move || match state.pointer_position.get() {
        Some(p) => {
            let world = app.workspace.with_value(|w| w.screen_to_world(p));
            format!("{:.0}, {:.0}", world.x, world.y)
        }
        None => String::from("—"),
    };
    let zoom = move || format!("{:.0}%", state.zoom.get() * 100.0);

    view! {
        <div class="statusbar">
            <span class="coords">{coordinates}</span>
            <span class="statusbar-sep">"·"</span>
            <button class="status-btn" aria-label=t("Zoom out") on:click=move |_| commands::zoom_out(&app)>
                <Icon svg=icons::ZOOM_OUT size=12/>
            </button>
            <button class="status-zoom" aria-label=t("Reset zoom") on:click=move |_| commands::reset_view(&app)>
                {zoom}
            </button>
            <button class="status-btn" aria-label=t("Zoom in") on:click=move |_| commands::zoom_in(&app)>
                <Icon svg=icons::ZOOM_IN size=12/>
            </button>
            <button class="status-btn" aria-label=t("Fit to content") on:click=move |_| commands::fit_to_content(&app)>
                <Icon svg=icons::FIT size=12/>
            </button>
        </div>
    }
}
