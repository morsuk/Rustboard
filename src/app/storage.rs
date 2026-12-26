use leptos::prelude::window;

use crate::misc::theme::Theme;

fn storage() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

fn read(key: &str) -> Option<String> {
    storage()?.get_item(key).ok().flatten()
}

fn write(key: &str, value: &str) {
    if let Some(storage) = storage() {
        let _ = storage.set_item(key, value);
    }
}

pub fn get_initial_ui_scale() -> f64 {
    read("ui_scale")
        .and_then(|v| v.parse::<f64>().ok())
        .filter(|v| (0.5..=3.0).contains(v))
        .unwrap_or(1.25)
}

pub fn get_initial_theme() -> Theme {
    if let Some(saved) = read("theme") {
        return Theme::from_str(&saved);
    }
    let prefers_light = window()
        .match_media("(prefers-color-scheme: light)")
        .ok()
        .flatten()
        .map(|m| m.matches())
        .unwrap_or(false);
    if prefers_light { Theme::Light } else { Theme::Dark }
}

pub fn save_theme(theme: Theme) {
    write("theme", theme.as_str());
}

pub fn save_ui_scale(scale: f64) {
    write("ui_scale", &scale.to_string());
}

pub fn load_board() -> Option<String> {
    read("board")
}

fn remove(key: &str) {
    if let Some(storage) = storage() {
        let _ = storage.remove_item(key);
    }
}

pub fn remove_legacy_board() {
    remove("board");
}

pub fn remove_legacy_macros() {
    remove("macros");
}

pub fn get_initial_name() -> String {
    read("collab_name")
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(crate::collab::default_name)
}

pub fn save_name(name: &str) {
    write("collab_name", name);
}

pub fn load_macros() -> Option<String> {
    read("macros")
}

pub fn load_language() -> Option<String> {
    read("language")
}

pub fn save_language(code: &str) {
    write("language", code);
}

pub fn saved_pack_codes() -> Vec<String> {
    read("langpacks")
        .map(|list| list.split(',').filter(|c| !c.is_empty()).map(str::to_string).collect())
        .unwrap_or_default()
}

pub fn load_pack(code: &str) -> Option<String> {
    read(&format!("langpack:{code}"))
}

pub fn save_pack(code: &str, json: &str) {
    write(&format!("langpack:{code}"), json);
    let mut codes = saved_pack_codes();
    if !codes.iter().any(|c| c == code) {
        codes.push(code.to_string());
        write("langpacks", &codes.join(","));
    }
}
