pub mod bridge;

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::CanvasRenderingContext2d;

use crate::app::{ApplicationContext, Dialog};
use crate::core::workspace::Workspace;
use crate::core::render_loop::{request_layers, request_redraw, PREVIEW};
use crate::math::vector2::Vector2;
use crate::core::base64;
use crate::whiteboard::objects;

const CURSOR_SEND_MS: f64 = 50.0;
const CURSOR_TTL_MS: f64 = 6000.0;
const COLORS: [&str; 8] = [
    "#e03131", "#1971c2", "#2f9e44", "#f08c00", "#9c36b5", "#0c8599", "#d6336c", "#5c7cfa",
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CollabStatus {
    #[default]
    Offline,
    Connecting,
    Hosting,
    Joined,
    Failed,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PeerInfo {
    pub id: String,
    pub name: String,
    pub color: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    Host,
    Guest,
}

struct Session {
    role: Role,
    my_id: String,
    ready: bool,
    synced: HashMap<u64, usize>,
    last_order: Vec<u64>,
    peers: Vec<PeerInfo>,
    last_cursor: Option<(f32, f32)>,
    last_cursor_sent: f64,
    last_revision: u64,
}

struct RemoteCursor {
    pos: Vector2,
    seen: f64,
}

thread_local! {
    static SESSION: RefCell<Option<Session>> = const { RefCell::new(None) };
    static CURSORS: RefCell<HashMap<String, RemoteCursor>> = RefCell::new(HashMap::new());
    /// Keeps the JS -> Rust callback alive.
    static CALLBACK: RefCell<Option<Closure<dyn FnMut(String, String, String)>>> = const { RefCell::new(None) };
}

fn color_for(id: &str) -> String {
    let hash: usize = id.bytes().map(|b| b as usize).sum();
    COLORS[hash % COLORS.len()].to_string()
}

pub fn default_name() -> String {
    format!("Guest {}", 100 + (js_sys::Math::random() * 900.0) as u32)
}

fn sanitize_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .filter(|c| !matches!(c, ',' | ';' | '|' | '~' | '\n' | '\r'))
        .take(20)
        .collect();
    let cleaned = cleaned.trim().to_string();
    if cleaned.is_empty() { "Guest".to_string() } else { cleaned }
}

fn invite_link(room: &str) -> String {
    let location = window().location();
    let origin = location.origin().unwrap_or_default();
    let path = location.pathname().unwrap_or_default();
    format!("{origin}{path}#join={room}")
}

fn peers_message(peers: &[PeerInfo]) -> String {
    let items: Vec<String> = peers
        .iter()
        .map(|p| format!("{},{},{}", p.id, sanitize_name(&p.name), p.color))
        .collect();
    format!("peers|{}", items.join(";"))
}

fn parse_peers(text: &str) -> Vec<PeerInfo> {
    text.split(';')
        .filter_map(|item| {
            let mut fields = item.splitn(3, ',');
            Some(PeerInfo {
                id: fields.next()?.to_string(),
                name: fields.next()?.to_string(),
                color: fields.next()?.to_string(),
            })
        })
        .collect()
}

fn with_session<R>(f: impl FnOnce(&mut Session) -> R) -> Option<R> {
    SESSION.with(|s| s.borrow_mut().as_mut().map(f))
}

fn role() -> Option<Role> {
    with_session(|s| s.role)
}

fn set_status(app: &ApplicationContext, status: CollabStatus, message: &str) {
    app.state.collab_status.set(status);
    app.state.collab_message.set(message.to_string());
}

fn publish_peers(app: &ApplicationContext) {
    let peers = with_session(|s| s.peers.clone()).unwrap_or_default();
    app.state.collab_peers.set(peers);
}

fn parse_ids(text: &str) -> Vec<u64> {
    text.split(',')
        .filter_map(|id| u64::from_str_radix(id, 16).ok())
        .collect()
}

fn order_message(ids: &[u64]) -> String {
    let list: Vec<String> = ids.iter().map(|id| format!("{id:x}")).collect();
    format!("order|{}", list.join(","))
}

pub fn is_guest() -> bool {
    SESSION.with(|s| s.borrow().as_ref().map(|x| x.role == Role::Guest).unwrap_or(false))
}

pub fn is_active() -> bool {
    SESSION.with(|s| s.borrow().is_some())
}

pub fn init_from_url(app: &ApplicationContext) {
    let hash = window().location().hash().unwrap_or_default();
    if let Some(room) = hash.strip_prefix("#join=") {
        if !room.is_empty() {
            app.state.collab_join_target.set(Some(room.to_string()));
            app.state.dialog.set(Some(Dialog::Share));
        }
    }
}

fn install_callback(app: ApplicationContext) -> js_sys::Function {
    let closure = Closure::<dyn FnMut(String, String, String)>::new(move |kind: String, from: String, data: String| {
        on_event(&app, &kind, &from, &data);
    });
    let function: js_sys::Function = closure.as_ref().unchecked_ref::<js_sys::Function>().clone();
    CALLBACK.with(|c| *c.borrow_mut() = Some(closure));
    return function
}

fn begin(app: &ApplicationContext, role: Role) -> Option<js_sys::Function> {
    if !bridge::available() {
        set_status(
            app,
            CollabStatus::Failed,
            &crate::i18n::t("The collaboration library (PeerJS) could not be loaded. Check your internet connection."),
        );
        return None;
    }
    teardown(app);
    SESSION.with(|s| {
        *s.borrow_mut() = Some(Session {
            role,
            my_id: String::new(),
            ready: role == Role::Host,
            synced: HashMap::new(),
            last_order: Vec::new(),
            peers: Vec::new(),
            last_cursor: None,
            last_cursor_sent: 0.0,
            last_revision: u64::MAX,
        })
    });
    set_status(app, CollabStatus::Connecting, "");
    Some(install_callback(*app))
}

pub fn start_hosting(app: &ApplicationContext) {
    if let Some(callback) = begin(app, Role::Host) {
        bridge::host(&callback);
    }
}

pub fn join(app: &ApplicationContext, room: String) {
    app.state.collab_join_target.set(None);
    if let Some(callback) = begin(app, Role::Guest) {
        bridge::join(&room, &callback);
    }
}

pub fn leave(app: &ApplicationContext) {
    teardown(app);
    set_status(app, CollabStatus::Offline, "");
}

fn teardown(app: &ApplicationContext) {
    bridge::close();
    SESSION.with(|s| *s.borrow_mut() = None);
    CURSORS.with(|c| c.borrow_mut().clear());
    app.state.collab_peers.set(Vec::new());
    app.state.collab_link.set(String::new());
    app.state.collab_room.set(String::new());
    request_layers(PREVIEW);
}

pub fn parse_room(input: &str) -> String {
    let input = input.trim();
    match input.split_once("join=") {
        Some((_, room)) => room.trim().to_string(),
        None => input.to_string(),
    }
}

pub fn copy_room(app: &ApplicationContext) {
    bridge::copy_text(&app.state.collab_room.get_untracked());
}

pub fn copy_link(app: &ApplicationContext) {
    bridge::copy_text(&app.state.collab_link.get_untracked());
}

pub fn tick(app: &ApplicationContext, now: f64, content_dirty: bool) {
    if !is_active() {
        return;
    }
    if content_dirty {
        sync_local(app);
    }
    send_cursor(app, now);
}

fn on_event(app: &ApplicationContext, kind: &str, from: &str, data: &str) {
    match kind {
        "open" => on_open(app, from),
        "peer-open" => {
            if role() == Some(Role::Guest) {
                let name = sanitize_name(&app.state.collab_name.get_untracked());
                bridge::send(&format!("hello|{name}"));
            }
        }
        "data" => handle_message(app, from, data),
        "peer-close" => on_peer_close(app, from),
        "error" => on_error(app, data),
        _ => {}
    }
}

fn on_open(app: &ApplicationContext, my_id: &str) {
    let name = sanitize_name(&app.state.collab_name.get_untracked());
    let is_host = with_session(|s| {
        s.my_id = my_id.to_string();
        if s.role == Role::Host {
            s.peers = vec![PeerInfo { id: my_id.to_string(), name, color: color_for(my_id) }];
        }
        s.role == Role::Host
    });
    if is_host == Some(true) {
        app.state.collab_link.set(invite_link(my_id));
        app.state.collab_room.set(my_id.to_string());
        publish_peers(app);
        reset_baseline(app);
        set_status(app, CollabStatus::Hosting, "");
    }
}

fn on_peer_close(app: &ApplicationContext, peer: &str) {
    match role() {
        Some(Role::Host) => {
            with_session(|s| s.peers.retain(|p| p.id != peer));
            CURSORS.with(|c| c.borrow_mut().remove(peer));
            publish_peers(app);
            let peers = with_session(|s| s.peers.clone()).unwrap_or_default();
            bridge::send(&peers_message(&peers));
            request_layers(PREVIEW);
        }
        Some(Role::Guest) => {
            teardown(app);
            set_status(app, CollabStatus::Failed, &crate::i18n::t("The host ended the session."));
        }
        None => {}
    }
}

fn on_error(app: &ApplicationContext, reason: &str) {
    let text = match reason {
        "peer-unavailable" => "That session doesn't exist (any more). Ask for a fresh link.",
        "timeout" => "Could not reach the host. They may be offline or behind a strict firewall.",
        "network" | "server-error" | "socket-error" | "socket-closed" => {
            "Could not reach the free PeerJS broker. Check your internet connection."
        }
        "browser-incompatible" => "This browser does not support WebRTC.",
        other => other,
    };
    let text = crate::i18n::t(text);
    teardown(app);
    set_status(app, CollabStatus::Failed, &text);
}

fn handle_message(app: &ApplicationContext, from: &str, message: &str) {
    let Some(role) = role() else { return };
    let (tag, rest) = message.split_once('|').unwrap_or((message, ""));

    match (role, tag) {
        (Role::Host, "hello") => host_accept_guest(app, from, rest),
        (Role::Host, "cursor") => {
            let mut fields = rest.split('|');
            if let (Some(x), Some(y)) = (fields.next(), fields.next()) {
                store_cursor(from, x, y);
                bridge::send_except(from, &format!("curs|{from}|{x}|{y}"));
            }
        }
        (Role::Host, "set") | (Role::Host, "del") | (Role::Host, "order") => {
            let inserted_or_reordered = apply_board_message(app, tag, rest);
            bridge::send_except(from, message);
            if inserted_or_reordered {
                broadcast_order(app);
            }
        }

        (Role::Guest, "state") => guest_load_state(app, rest),
        (Role::Guest, "peers") => {
            let peers = parse_peers(rest);
            with_session(|s| s.peers = peers);
            publish_peers(app);
        }
        (Role::Guest, "curs") => {
            let mut fields = rest.split('|');
            if let (Some(id), Some(x), Some(y)) = (fields.next(), fields.next(), fields.next()) {
                store_cursor(id, x, y);
            }
        }
        (Role::Guest, "set") | (Role::Guest, "del") | (Role::Guest, "order") => {
            apply_board_message(app, tag, rest);
        }
        _ => {}
    }
}

fn store_cursor(id: &str, x: &str, y: &str) {
    if let (Ok(x), Ok(y)) = (x.parse::<f32>(), y.parse::<f32>()) {
        CURSORS.with(|c| {
            c.borrow_mut()
                .insert(id.to_string(), RemoteCursor { pos: Vector2::new(x, y), seen: js_sys::Date::now() })
        });
        request_layers(PREVIEW);
    }
}

fn host_accept_guest(app: &ApplicationContext, guest: &str, name: &str) {
    let info = PeerInfo { id: guest.to_string(), name: sanitize_name(name), color: color_for(guest) };
    with_session(|s| {
        s.peers.retain(|p| p.id != guest);
        s.peers.push(info);
    });
    publish_peers(app);

    let snapshot = app.workspace.with_value(|w| base64::encode(&w.to_sync_bytes()));
    bridge::send_to(guest, &format!("state|{snapshot}"));
    let peers = with_session(|s| s.peers.clone()).unwrap_or_default();
    bridge::send(&peers_message(&peers));
}

fn guest_load_state(app: &ApplicationContext, text: &str) {
    let mut loaded = false;
    if let Some(bytes) = base64::decode(text) {
        app.workspace.update_value(|w| loaded = w.load_sync_bytes(&bytes));
    }
    if !loaded {
        return;
    }
    reset_baseline(app);
    with_session(|s| s.ready = true);
    set_status(app, CollabStatus::Joined, "");
    crate::whiteboard::board::refresh_selection(app);
    request_redraw();
}

fn reset_baseline(app: &ApplicationContext) {
    let items = app.workspace.with_value(|w| w.object_ids());
    with_session(|s| {
        s.last_order = items.iter().map(|(id, _)| *id).collect();
        s.synced = items.into_iter().collect();
    });
}

fn apply_board_message(app: &ApplicationContext, tag: &str, rest: &str) -> bool {
    let mut structural = false;
    match tag {
        "set" => {
            let Some((id_hex, payload)) = rest.split_once('~') else { return false };
            let Ok(id) = u64::from_str_radix(id_hex, 16) else { return false };
            let Some(record) = base64::decode(payload) else { return false };
            let Some(object) = objects::decode_record(&record) else { return false };
            let object = object.with_id(id);
            let ptr = Rc::as_ptr(&object) as *const () as usize;
            app.workspace.update_value(|w| structural = w.remote_upsert(object));
            with_session(|s| s.synced.insert(id, ptr));
        }
        "del" => {
            if let Ok(id) = u64::from_str_radix(rest.trim(), 16) {
                app.workspace.update_value(|w| {
                    w.remote_remove(id);
                });
                with_session(|s| s.synced.remove(&id));
            }
        }
        "order" => {
            let ids = parse_ids(rest);
            app.workspace.update_value(|w| w.remote_reorder(&ids));
            let order = app.workspace.with_value(|w| w.object_ids());
            with_session(|s| s.last_order = order.iter().map(|(id, _)| *id).collect());
            structural = true;
        }
        _ => {}
    }
    crate::whiteboard::board::refresh_selection(app);
    request_redraw();
    structural
}

fn broadcast_order(app: &ApplicationContext) {
    let order: Vec<u64> = app.workspace.with_value(|w| w.object_ids().into_iter().map(|(id, _)| id).collect());
    with_session(|s| s.last_order = order.clone());
    bridge::send(&order_message(&order));
}


fn sync_local(app: &ApplicationContext) {
    if with_session(|s| s.ready) != Some(true) {
        return;
    }
    let revision = app.workspace.with_value(|w| w.objects_revision());
    if with_session(|s| std::mem::replace(&mut s.last_revision, revision) == revision) == Some(true) {
        return;
    }
    let items: Vec<(u64, usize)> = app
        .workspace
        .with_value(|w| w.object_ids())
        .into_iter()
        .filter(|(id, _)| *id != 0)
        .collect();

    let mut changed: HashSet<u64> = HashSet::new();
    let mut removed: Vec<u64> = Vec::new();
    let mut reorder: Option<Vec<u64>> = None;

    with_session(|s| {
        let present: HashSet<u64> = items.iter().map(|(id, _)| *id).collect();
        for (id, ptr) in &items {
            if s.synced.get(id) != Some(ptr) {
                changed.insert(*id);
            }
        }
        removed = s.synced.keys().filter(|id| !present.contains(id)).copied().collect();

        let order: Vec<u64> = items.iter().map(|(id, _)| *id).collect();
        let was: HashSet<u64> = s.last_order.iter().copied().collect();
        let now_common: Vec<u64> = order.iter().copied().filter(|id| was.contains(id)).collect();
        let last_common: Vec<u64> = s.last_order.iter().copied().filter(|id| present.contains(id)).collect();
        if now_common != last_common {
            reorder = Some(order.clone());
        }

        for (id, ptr) in &items {
            if changed.contains(id) {
                s.synced.insert(*id, *ptr);
            }
        }
        for id in &removed {
            s.synced.remove(id);
        }
        s.last_order = order;
    });

    if changed.is_empty() && removed.is_empty() && reorder.is_none() {
        return;
    }

    let mut messages: Vec<String> = Vec::new();
    app.workspace.with_value(|w| {
        for id in &changed {
            if let Some(object) = w.object_by_id(*id) {
                messages.push(format!("set|{:x}~{}", id, base64::encode(&objects::encode(object))));
            }
        }
    });
    for id in &removed {
        messages.push(format!("del|{id:x}"));
    }
    if let Some(order) = reorder {
        messages.push(order_message(&order));
    }
    for message in messages {
        bridge::send(&message);
    }
}

fn send_cursor(app: &ApplicationContext, now: f64) {
    let Some(pointer) = app.state.pointer_position.get_untracked() else { return };
    let world = app.workspace.with_value(|w| w.screen_to_world(pointer));

    let decision = with_session(|s| {
        if !s.ready || now - s.last_cursor_sent < CURSOR_SEND_MS {
            return None;
        }
        let rounded = (world.x.round(), world.y.round());
        if s.last_cursor == Some(rounded) {
            return None;
        }
        s.last_cursor = Some(rounded);
        s.last_cursor_sent = now;
        Some((s.role, s.my_id.clone(), rounded))
    })
    .flatten();

    if let Some((role, my_id, (x, y))) = decision {
        match role {
            Role::Guest => bridge::send(&format!("cursor|{x}|{y}")),
            Role::Host => bridge::send(&format!("curs|{my_id}|{x}|{y}")),
        }
    }
}


pub fn draw_cursors(ctx: &CanvasRenderingContext2d, ws: &Workspace) {
    let now = js_sys::Date::now();
    let peers = with_session(|s| s.peers.clone()).unwrap_or_default();
    CURSORS.with(|cursors| {
        for (id, cursor) in cursors.borrow().iter() {
            if now - cursor.seen > CURSOR_TTL_MS {
                continue;
            }
            let (name, color) = peers
                .iter()
                .find(|p| &p.id == id)
                .map(|p| (p.name.clone(), p.color.clone()))
                .unwrap_or_else(|| ("Guest".to_string(), color_for(id)));
            let at = ws.world_to_screen(cursor.pos);
            let (x, y) = (at.x as f64, at.y as f64);

            ctx.save();
            ctx.begin_path();
            ctx.move_to(x, y);
            ctx.line_to(x + 11.0, y + 14.0);
            ctx.line_to(x + 4.5, y + 13.0);
            ctx.line_to(x, y + 19.0);
            ctx.close_path();
            ctx.set_fill_style_str(&color);
            ctx.fill();
            ctx.set_stroke_style_str("#ffffff");
            ctx.set_line_width(1.5);
            ctx.stroke();

            let width = name.chars().count() as f64 * 6.6 + 12.0;
            ctx.set_fill_style_str(&color);
            ctx.fill_rect(x + 12.0, y + 14.0, width, 18.0);
            ctx.set_fill_style_str("#ffffff");
            ctx.set_font("12px system-ui, sans-serif");
            ctx.set_text_baseline("middle");
            ctx.set_text_align("left");
            let _ = ctx.fill_text(&name, x + 18.0, y + 23.5);
            ctx.restore();
        }
    });
}
