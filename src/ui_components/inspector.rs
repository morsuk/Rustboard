use leptos::prelude::*;

use crate::i18n::t;

use crate::app::ApplicationContext;
use crate::misc::icons;
use crate::ui_components::config::{inspector_panels, PanelDefinition};
use crate::ui_components::icon::Icon;
use crate::whiteboard::tools;

#[component]
pub fn Inspector() -> impl IntoView {
    let app = expect_context::<ApplicationContext>();
    let state = app.state;
    let panels = inspector_panels();
    let for_empty_check = panels.clone();

    view! {
        <aside class="inspector" aria-label=t("Inspector") hidden=move || !state.show_inspector.get()>
            <div class="inspector-head">
                <span>{t("Properties")}</span>
                <span class="tool-chip">
                    {move || tools::find(state.active_tool.get()).map(|tool| t(tool.label())).unwrap_or_default()}
                </span>
            </div>
            {panels.into_iter().map(|def| view! { <PanelView def=def/> }).collect_view()}
            <p
                class="inspector-empty"
                hidden=move || for_empty_check.iter().any(|d| d.applies(state.active_tool.get(), &app))
            >
                {t("Nothing to adjust for this tool.")}
            </p>
        </aside>
    }
}

#[component]
fn PanelView(def: PanelDefinition) -> impl IntoView {
    let app = expect_context::<ApplicationContext>();
    let state = app.state;
    let open = RwSignal::new(def.open);
    let body = (def.body)();

    view! {
        <section
            class="panel"
            class:collapsed=move || !open.get()
            hidden=move || !def.applies(state.active_tool.get(), &app)
        >
            <button
                class="panel-head"
                aria-expanded=move || open.get().to_string()
                on:click=move |_| open.update(|o| *o = !*o)
            >
                <span>{t(def.title)}</span>
                <Icon svg=icons::CHEVRON size=14/>
            </button>
            <div class="panel-body">{body}</div>
        </section>
    }
}
