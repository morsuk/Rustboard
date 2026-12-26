use leptos::prelude::*;

use crate::i18n::t;

use crate::app::commands;
use crate::app::ApplicationContext;
use crate::ui_components::config::{toolbar_items, ToolbarItem};
use crate::ui_components::icon::Icon;

#[component]
pub fn Toolbar() -> impl IntoView {
    let app = expect_context::<ApplicationContext>();
    let state = app.state;

    let buttons = toolbar_items()
        .into_iter()
        .map(|item| match item {
            ToolbarItem::Separator => view! { <div class="toolbar-sep"></div> }.into_any(),
            ToolbarItem::Tool(tool) => {
                let id = tool.id();
                let label = t(tool.label());
                let icon = tool.icon();
                let tip = match tool.shortcut() {
                    Some(key) => format!("{} ({})", label, key.to_ascii_uppercase()),
                    None => label.to_string(),
                };
                view! {
                    <button
                        class="tool-btn"
                        class:active=move || state.active_tool.get() == id
                        data-tip=tip
                        aria-label=label
                        on:click=move |_| commands::select_tool(&app, id)
                    >
                        <Icon svg=icon/>
                    </button>
                }
                .into_any()
            }
            ToolbarItem::Action(action) => {
                let icon = action.icon;
                let action_label = t(action.label);
                view! {
                    <button
                        class="tool-btn"
                        data-tip=action_label.clone()
                        aria-label=action_label
                        on:click=move |_| (action.run)(&app)
                    >
                        <Icon svg=icon/>
                    </button>
                }
                .into_any()
            }
        })
        .collect_view();

    view! {
        <aside class="toolbar" aria-label=t("Tools") hidden=move || !state.show_toolbar.get()>
            {buttons}
        </aside>
    }
}
