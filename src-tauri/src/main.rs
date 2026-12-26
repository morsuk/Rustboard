// Keeps the console window away on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use base64::Engine;
use tauri::Manager;
use tauri_plugin_dialog::DialogExt;

/// Asks where to save and writes the file. Web browsers can download files by themselves, but
/// the desktop webview cannot, so the web app calls this instead (see `src/desktop.js`).
/// Returns false if the user cancelled.
#[tauri::command]
async fn save_file(app: tauri::AppHandle, name: String, data_base64: String) -> Result<bool, String> {
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(data_base64)
        .map_err(|e| e.to_string())?;

    let Some(path) = app.dialog().file().set_file_name(&name).blocking_save_file() else {
        return Ok(false);
    };
    let path = path.into_path().map_err(|e| e.to_string())?;
    std::fs::write(path, bytes).map_err(|e| e.to_string())?;
    Ok(true)
}

/// File for `key` in the app's data folder (only plain names are allowed).
fn kv_path(app: &tauri::AppHandle, key: &str) -> Result<std::path::PathBuf, String> {
    let safe: String = key
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    if safe.is_empty() {
        return Err("invalid key".to_string());
    }
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join(format!("{safe}.bin")))
}

/// Saves the autosaved board / macros next to the app (see `src/store.js`).
#[tauri::command]
fn kv_put(app: tauri::AppHandle, key: String, data_base64: String) -> Result<(), String> {
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(data_base64)
        .map_err(|e| e.to_string())?;
    let path = kv_path(&app, &key)?;
    // Write to a temporary file first so a crash can never leave a half-written save behind.
    let temp = path.with_extension("tmp");
    std::fs::write(&temp, bytes).map_err(|e| e.to_string())?;
    std::fs::rename(&temp, &path).map_err(|e| e.to_string())
}

#[tauri::command]
fn kv_get(app: tauri::AppHandle, key: String) -> Result<Option<String>, String> {
    match std::fs::read(kv_path(&app, &key)?) {
        Ok(bytes) => Ok(Some(base64::engine::general_purpose::STANDARD.encode(bytes))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![save_file, kv_put, kv_get])
        .run(tauri::generate_context!())
        .expect("error while running the whiteboard");
}
