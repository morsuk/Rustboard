use wasm_bindgen::prelude::*;

#[wasm_bindgen(module = "/src/collab/collab.js")]
extern "C" {
    #[wasm_bindgen(js_name = collabAvailable)]
    pub fn available() -> bool;

    #[wasm_bindgen(js_name = collabHost)]
    pub fn host(callback: &js_sys::Function);

    #[wasm_bindgen(js_name = collabJoin)]
    pub fn join(host_id: &str, callback: &js_sys::Function);

    #[wasm_bindgen(js_name = collabSend)]
    pub fn send(data: &str);

    #[wasm_bindgen(js_name = collabSendTo)]
    pub fn send_to(peer: &str, data: &str);

    #[wasm_bindgen(js_name = collabSendExcept)]
    pub fn send_except(peer: &str, data: &str);

    #[wasm_bindgen(js_name = collabClose)]
    pub fn close();

    #[wasm_bindgen(js_name = copyText)]
    pub fn copy_text(text: &str);
}
