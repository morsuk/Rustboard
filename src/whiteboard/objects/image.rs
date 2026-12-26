//! A picture on the board (pasted, dropped or inserted). The encoded image (PNG / JPEG / WebP, ...)
//! is kept as bytes so it is saved inside the board file; the browser decodes it lazily when it is
//! first drawn.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlImageElement};

use crate::core::binary::{Reader, Writer};
use crate::core::render_loop::request_redraw;
use crate::core::style::{Capabilities, ObjectStyle};
use crate::core::workspace::{ObjectRef, WorkspaceObject};
use crate::math::bounding_box::BoundingBox;
use crate::math::vector2::Vector2;
use crate::media;
use crate::whiteboard::objects::frame::Frame;

/// The pixels of an image; shared by every copy of the object.
struct ImageData {
    mime: String,
    bytes: Vec<u8>,
    width: u32,
    height: u32,
    element: RefCell<Option<HtmlImageElement>>,
    loaded: Rc<Cell<bool>>,
}

#[derive(Clone)]
pub struct ImageObject {
    id: u64,
    data: Rc<ImageData>,
    frame: Frame,
    opacity: f32,
}

impl ImageObject {
    pub fn new(bytes: Vec<u8>, mime: String, width: u32, height: u32, frame: Frame) -> Self {
        ImageObject {
            id: 0,
            data: Rc::new(ImageData {
                mime,
                bytes,
                width,
                height,
                element: RefCell::new(None),
                loaded: Rc::new(Cell::new(false)),
            }),
            frame,
            opacity: 1.0,
        }
    }

    /// Centred on `center`; shrunk so its longer side is at most `max_side` (never enlarged).
    pub fn placed(bytes: Vec<u8>, mime: String, width: u32, height: u32, center: Vector2, max_side: f32) -> Self {
        let longest = width.max(height).max(1) as f32;
        let scale = (max_side / longest).min(1.0);
        let size = Vector2::new(width as f32 * scale, height as f32 * scale);
        Self::new(bytes, mime, width, height, Frame::centered(center, size))
    }

    /// The browser image, once it has been decoded (decoding starts the first time it is needed).
    fn element(&self) -> Option<HtmlImageElement> {
        if self.data.element.borrow().is_none() {
            let loaded = self.data.loaded.clone();
            let on_load = Closure::<dyn FnMut()>::new(move || {
                loaded.set(true);
                request_redraw();
            });
            let element = media::create_image(&self.data.bytes, &self.data.mime, on_load.as_ref().unchecked_ref());
            on_load.forget();
            *self.data.element.borrow_mut() = Some(element);
        }
        if self.data.loaded.get() {
            self.data.element.borrow().clone()
        } else {
            None
        }
    }

    pub fn read_binary(r: &mut Reader) -> Option<ObjectRef> {
        let mime = r.str()?;
        let bytes = r.bytes()?.to_vec();
        let width = r.u32()?;
        let height = r.u32()?;
        let frame = r.frame()?;
        let opacity = r.f32()?;
        let mut object = ImageObject::new(bytes, mime, width, height, frame);
        object.opacity = opacity;
        Some(Rc::new(object))
    }
}

impl WorkspaceObject for ImageObject {
    fn draw(&self, ctx: &CanvasRenderingContext2d) {
        let b = self.frame.bbox;
        ctx.save();
        self.frame.apply(ctx);
        ctx.set_global_alpha(self.opacity as f64);
        match self.element() {
            Some(image) => {
                let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                    &image,
                    b.x0 as f64,
                    b.y0 as f64,
                    b.width() as f64,
                    b.height() as f64,
                );
            }
            None => {
                // Still decoding.
                ctx.set_fill_style_str("#e9ecef");
                ctx.fill_rect(b.x0 as f64, b.y0 as f64, b.width() as f64, b.height() as f64);
            }
        }
        ctx.restore();
    }

    fn bounds(&self) -> BoundingBox {
        self.frame.aabb()
    }

    fn hit_test(&self, point: Vector2, tolerance: f32) -> bool {
        let local = self.frame.to_local(point);
        self.frame
            .bbox
            .inflate(Vector2::new(tolerance * 2.0, tolerance * 2.0))
            .point_intersects(local)
    }

    fn translated(&self, delta: Vector2) -> ObjectRef {
        Rc::new(ImageObject { frame: self.frame.translated(delta), ..self.clone() })
    }

    fn rotated(&self, angle: f32, center: Vector2) -> ObjectRef {
        Rc::new(ImageObject { frame: self.frame.rotated(angle, center), ..self.clone() })
    }

    fn resized(&self, from: BoundingBox, to: BoundingBox) -> ObjectRef {
        Rc::new(ImageObject { frame: self.frame.resized(from, to), ..self.clone() })
    }

    fn style(&self) -> ObjectStyle {
        ObjectStyle { opacity: self.opacity, ..ObjectStyle::default() }
    }

    fn capabilities(&self) -> Capabilities {
        Capabilities::NONE
    }

    fn with_style(&self, new: ObjectStyle) -> ObjectRef {
        Rc::new(ImageObject { opacity: new.opacity.clamp(0.0, 1.0), ..self.clone() })
    }

    fn id(&self) -> u64 {
        self.id
    }

    fn with_id(&self, id: u64) -> ObjectRef {
        Rc::new(ImageObject { id, ..self.clone() })
    }

    fn tag(&self) -> u8 {
        7
    }

    fn write_binary(&self, w: &mut Writer) {
        w.str(&self.data.mime);
        w.bytes(&self.data.bytes);
        w.u32(self.data.width);
        w.u32(self.data.height);
        w.frame(&self.frame);
        w.f32(self.opacity);
    }
}
