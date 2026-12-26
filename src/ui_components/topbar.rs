use leptos::prelude::*;

use crate::i18n::t;

use crate::app::commands;
use crate::app::ApplicationContext;
use crate::app::Dialog;
use crate::collab::CollabStatus;
use crate::misc::icons;
use crate::misc::theme::Theme;
use crate::ui_components::config::{menus, MenuItem};
use crate::ui_components::icon::Icon;

#[component]
pub fn TopBar() -> impl IntoView {
    let app = expect_context::<ApplicationContext>();
    let state = app.state;
    let open: RwSignal<Option<usize>> = RwSignal::new(None);

    let menu_views = menus()
        .into_iter()
        .enumerate()
        .map(|(index, menu)| {
            let label = menu.label;
            let items = menu
                .items
                .into_iter()
                .map(|item| match item {
                    MenuItem::Separator => view! { <div class="menu-sep"></div> }.into_any(),
                    MenuItem::Action(action) => view! {
                        <button
                            class="menu-item"
                            role="menuitem"
                            on:click=move |_| {
                                open.set(None);
                                (action.run)(&app);
                            }
                        >
                            <span class="menu-check">
                                {move || if action.checked.is_some_and(|f| f(&app)) { "✓" } else { "" }}
                            </span>
                            <span class="menu-label">{t(action.label)}</span>
                            <span class="menu-hint">{action.hint.unwrap_or("")}</span>
                        </button>
                    }
                    .into_any(),
                })
                .collect_view();

            view! {
                <div class="menu" class:open=move || open.get() == Some(index)>
                    <button
                        class="menu-button"
                        on:click=move |_| {
                            open.update(|o| *o = if *o == Some(index) { None } else { Some(index) })
                        }
                        on:pointerenter=move |_| {
                            if open.get_untracked().is_some() {
                                open.set(Some(index));
                            }
                        }
                    >
                        {t(label)}
                    </button>
                    <div class="menu-list" role="menu">{items}</div>
                </div>
            }
        })
        .collect_view();

    view! {
        <header class="topbar">
            <div class="brand">{t("Whiteboard")}</div>
            <nav class="menus">{menu_views}</nav>
            <div class="topbar-spacer"></div>
            <button
                class="share-btn"
                aria-label=t("Language")
                on:click=move |_| commands::show_dialog(&app, Dialog::Language)
            >
                <Icon svg=icons::GLOBE/>
                <span>{move || state.language.get().to_uppercase()}</span>
            </button>
            <button
                class="share-btn"
                class:active=move || state.collab_status.get() != CollabStatus::Offline
                aria-label=t("Collaborate")
                on:click=move |_| commands::show_dialog(&app, Dialog::Share)
            >
                <Icon svg=icons::USERS/>
                <span>
                    {move || match state.collab_status.get() {
                        CollabStatus::Offline | CollabStatus::Failed => t("Share"),
                        CollabStatus::Connecting => t("Connecting…"),
                        CollabStatus::Hosting | CollabStatus::Joined => crate::i18n::tf(
                            "{n} online",
                            &[("n", state.collab_peers.get().len().max(1).to_string())],
                        ),
                    }}
                </span>
            </button>
            <button
                class="icon-btn"
                aria-label=t("Toggle inspector")
                class:active=move || state.show_inspector.get()
                on:click=move |_| state.show_inspector.update(|v| *v = !*v)
            >
                <Icon svg=icons::PANEL_RIGHT/>
            </button>
            <button class="icon-btn" aria-label=t("Switch theme") on:click=move |_| commands::toggle_theme(&app)>
                {move || {
                    let d = if state.theme.get() == Theme::Dark { icons::SUN } else { icons::MOON };
                    view! { <Icon svg=d/> }
                }}
            </button>
        </header>
        <Show when=move || open.get().is_some()>
            <div class="menu-backdrop" on:click=move |_| open.set(None)></div>
        </Show>
    }
}
