use wasm_bindgen::prelude::*;

#[wasm_bindgen(module = "/src/media.js")]
extern "C" {

    #[wasm_bindgen(js_name = createImage)]
    pub fn create_image(bytes: &[u8], mime: &str, on_load: &js_sys::Function) -> web_sys::HtmlImageElement;

    #[wasm_bindgen(js_name = imagesFromPaste)]
    pub fn images_from_paste(event: &web_sys::Event, max_side: u32, cb: &js_sys::Function) -> bool;

    #[wasm_bindgen(js_name = imagesFromDrop)]
    pub fn images_from_drop(event: &web_sys::Event, max_side: u32, cb: &js_sys::Function) -> bool;

    #[wasm_bindgen(js_name = pickImages)]
    pub fn pick_images(max_side: u32, cb: &js_sys::Function);

    #[wasm_bindgen(js_name = downloadBytes)]
    pub fn download_bytes(name: &str, bytes: &[u8], mime: &str);
}
