use wasm_bindgen::prelude::*;

#[wasm_bindgen(module = "/src/desktop.js")]
extern "C" {
    #[wasm_bindgen(js_name = isDesktop)]
    pub fn is_desktop() -> bool;

    #[wasm_bindgen(js_name = saveBase64)]
    pub fn save_base64(name: &str, data_base64: &str);

    #[wasm_bindgen(js_name = textToBase64)]
    pub fn text_to_base64(text: &str) -> String;
}


pub fn save_text(name: &str, text: &str) -> bool {
    if is_desktop() {
        save_base64(name, &text_to_base64(text));
        true
    } else {
        false
    }
}


pub fn save_bytes(name: &str, bytes: &[u8]) -> bool {
    if is_desktop() {
        save_base64(name, &crate::core::base64::encode(bytes));
        true
    } else {
        false
    }
}

pub fn save_data_url(name: &str, data_url: &str) -> bool {
    if !is_desktop() {
        return false;
    }
    match data_url.split_once(',') {
        Some((_, base64)) => {
            save_base64(name, base64);
            true
        }
        None => false,
    }
}
