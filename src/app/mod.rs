pub mod commands;
mod shortcuts;
pub mod state;
pub mod storage;

use leptos::prelude::*;

use crate::core::render_loop::request_redraw;
use crate::ui_components::{BoardCanvas, DialogHost, Inspector, StatusBar, Toolbar, TopBar};

pub use state::{AppState, ApplicationContext, Dialog};
use crate::misc::theme::Theme;

#[component]
pub fn App() -> impl IntoView {
    let app: ApplicationContext = ApplicationContext::provide();
    let state: AppState = app.state;

    Effect::new(move |_| {
        let theme: Theme = state.theme.get();
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("data-theme", theme.as_str());
        }
        storage::save_theme(theme);
    });

    Effect::new(move |_| {
        let scale: f64 = state.ui_scale.get();
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("style", &format!("--ui-scale:{scale}"));
        }
        storage::save_ui_scale(scale);
    });

    Effect::new(move |_| {
        state.show_grid.track();
        state.active_tool.track();
        state.eraser_size.track();
        state.canvas_size.track();
        request_redraw();
    });

    shortcuts::install(app);
    crate::collab::init_from_url(&app);

    view! {
        <div class="app">
            {move || {
                state.language.track();
                view! { <TopBar/> }
            }}
            <div class="workspace-row">
                {move || {
                    state.language.track();
                    view! { <Toolbar/> }
                }}
                <main class="canvas-area">
                    <BoardCanvas/>
                    {move || {
                        state.language.track();
                        view! { <StatusBar/> }
                    }}
                </main>
                {move || {
                    state.language.track();
                    view! { <Inspector/> }
                }}
            </div>
            {move || {
                state.language.track();
                view! { <DialogHost/> }
            }}
        </div>
    }
}
