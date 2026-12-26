//! Language chooser: pick a pack, import a new one, or download the template to translate.

use leptos::prelude::*;

use crate::app::{commands, ApplicationContext};
use crate::i18n::{self, t};

#[component]
pub fn LanguageDialog() -> impl IntoView {
    let app = expect_context::<ApplicationContext>();
    let state = app.state;

    view! {
        <div class="share">
            <div class="lang-list">
                {move || {
                    let active = state.language.get();
                    i18n::languages()
                        .into_iter()
                        .map(|(code, name)| {
                            let is_active = code == active;
                            let pick = code.clone();
                            view! {
                                <button
                                    class="lang-btn"
                                    class:active=move || is_active
                                    on:click=move |_| commands::set_language(&app, &pick)
                                >
                                    <span class="lang-name">{name}</span>
                                    <span class="lang-code">{code.to_uppercase()}</span>
                                </button>
                            }
                        })
                        .collect_view()
                }}
            </div>

            <div class="share-error" hidden=move || state.language_message.get().is_empty()>
                {move || state.language_message.get()}
            </div>

            <div class="button-row">
                <button class="action-btn" on:click=move |_| commands::import_language_pack(&app)>
                    {t("Import language pack…")}
                </button>
                <button class="action-btn" on:click=move |_| commands::download_language_template(&app)>
                    {t("Download template")}
                </button>
            </div>
            <p class="panel-note">
                {t("A language pack is a JSON file with the English texts as keys. Download the template, translate the values, and import it.")}
            </p>
        </div>
    }
}
