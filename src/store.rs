
use std::cell::Cell;

use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

#[wasm_bindgen(module = "/src/store.js")]
extern "C" {
    #[wasm_bindgen(js_name = storeGet)]
    fn store_get(key: &str) -> js_sys::Promise;

    #[wasm_bindgen(js_name = storePut)]
    fn store_put(key: &str, bytes: &[u8]) -> js_sys::Promise;
}

thread_local! {
    static READY: Cell<bool> = const { Cell::new(false) };
}

pub fn mark_ready() {
    READY.with(|r| r.set(true));
}

pub fn is_ready() -> bool {
    READY.with(|r| r.get())
}

pub async fn get(key: &str) -> Option<Vec<u8>> {
    let value = JsFuture::from(store_get(key)).await.ok()?;
    if value.is_null() || value.is_undefined() {
        None
    } else {
        Some(js_sys::Uint8Array::new(&value).to_vec())
    }
}

pub fn put(key: &str, bytes: &[u8]) {
    let _ = store_put(key, bytes);
}
