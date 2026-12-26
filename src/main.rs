#![allow(dead_code)]

mod app;
mod collab;
mod core;
mod desktop;
mod i18n;
mod media;
mod math;
mod misc;
mod store;
mod ui_components;
mod whiteboard;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(app::App);
}
