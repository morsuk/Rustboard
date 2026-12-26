//! Collaboration dialog: start a session, copy the invite link, see who is online.

use leptos::prelude::*;

use crate::i18n::t;

use crate::app::{storage, ApplicationContext};
use crate::collab::{self, CollabStatus};

fn peers_list(app: ApplicationContext) -> AnyView {
    let state = app.state;
    view! {
        <div class="peers">
            {move || {
                state
                    .collab_peers
                    .get()
                    .into_iter()
                    .map(|peer| {
                        view! {
                            <div class="peer">
                                <span class="peer-dot" style=format!("background:{}", peer.color)></span>
                                <span>{peer.name}</span>
                            </div>
                        }
                    })
                    .collect_view()
            }}
        </div>
    }
    .into_any()
}

fn start_view(app: ApplicationContext) -> AnyView {
    let code = RwSignal::new(String::new());
    view! {
        <p>
            {t("Draw together in real time. You get a link; everyone who opens it joins your board and sees changes, cursors and names live.")}
        </p>
        <button class="action-btn primary wide" on:click=move |_| collab::start_hosting(&app)>
            {t("Start a session")}
        </button>
        <div class="poly-section">{t("Join with a code or link")}</div>
        <div class="share-link">
            <input
                class="poly-label-input"
                type="text"
                placeholder=t("Paste a code or link")
                prop:value=move || code.get()
                on:input:target=move |ev| code.set(ev.target().value())
            />
            <button
                class="action-btn"
                on:click=move |_| {
                    let room = collab::parse_room(&code.get_untracked());
                    if !room.is_empty() {
                        collab::join(&app, room);
                    }
                }
            >
                {t("Join")}
            </button>
        </div>
    }
    .into_any()
}

fn invite_view(app: ApplicationContext, room: String) -> AnyView {
    view! {
        <p>{t("You were invited to a shared whiteboard.")}</p>
        <p class="panel-note">{t("Joining replaces the board you have open here with the host's board.")}</p>
        <div class="button-row">
            <button class="action-btn primary" on:click=move |_| collab::join(&app, room.clone())>{t("Join session")}</button>
            <button class="action-btn" on:click=move |_| app.state.collab_join_target.set(None)>{t("Not now")}</button>
        </div>
    }
    .into_any()
}

fn hosting_view(app: ApplicationContext) -> AnyView {
    let state = app.state;
    view! {
        <p>{t("Share this link. Keep this tab open while you work together.")}</p>
        <div class="share-link">
            <input
                class="poly-label-input"
                type="text"
                readonly=true
                prop:value=move || state.collab_link.get()
            />
            <button class="action-btn" on:click=move |_| collab::copy_link(&app)>{t("Copy")}</button>
        </div>
        <div class="field field-seg">
            <span class="field-label">{t("Room code")}</span>
            <div class="share-link">
                <input class="poly-label-input" type="text" readonly=true prop:value=move || state.collab_room.get()/>
                <button class="action-btn" on:click=move |_| collab::copy_room(&app)>{t("Copy code")}</button>
            </div>
        </div>
        <p class="panel-note">
            {t("Using the desktop app? Send the room code: others paste it under Share, in the app or on the web.")}
        </p>
        <div class="poly-section">{t("Online")}</div>
        {peers_list(app)}
        <button class="action-btn wide" on:click=move |_| collab::leave(&app)>{t("End session")}</button>
    }
    .into_any()
}

fn joined_view(app: ApplicationContext) -> AnyView {
    view! {
        <p>{t("You are connected. Everything you draw is shared, and you see what the others do.")}</p>
        <div class="poly-section">{t("Online")}</div>
        {peers_list(app)}
        <button class="action-btn wide" on:click=move |_| collab::leave(&app)>{t("Leave session")}</button>
    }
    .into_any()
}

#[component]
pub fn ShareDialog() -> impl IntoView {
    let app = expect_context::<ApplicationContext>();
    let state = app.state;

    view! {
        <div class="share">
            <label class="field field-seg">
                <span class="field-label">{t("Your name")}</span>
                <input
                    class="poly-label-input"
                    type="text"
                    maxlength="20"
                    prop:value=move || state.collab_name.get()
                    on:input:target=move |ev| {
                        let name = ev.target().value();
                        storage::save_name(&name);
                        state.collab_name.set(name);
                    }
                />
            </label>

            <div class="share-error" hidden=move || state.collab_message.get().is_empty()>
                {move || state.collab_message.get()}
            </div>

            {move || {
                match (state.collab_status.get(), state.collab_join_target.get()) {
                    (_, Some(room)) => invite_view(app, room),
                    (CollabStatus::Offline, None) | (CollabStatus::Failed, None) => start_view(app),
                    (CollabStatus::Connecting, None) => {
                        view! { <p class="panel-note">{t("Connecting…")}</p> }.into_any()
                    }
                    (CollabStatus::Hosting, None) => hosting_view(app),
                    (CollabStatus::Joined, None) => joined_view(app),
                }
            }}

            <p class="panel-note">
                {t("Board data goes straight between the browsers (WebRTC, peer-to-peer). The free PeerJS broker only introduces you to each other; if a direct connection is impossible on your network, the free Open Relay service forwards the encrypted traffic.")}
            </p>
        </div>
    }
}
