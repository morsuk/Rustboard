use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d as Ctx, HtmlCanvasElement};

use crate::math::vector2::Vector2;

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct CanvasSize {
    pub width: f64,
    pub height: f64,
    pub dpr: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct PointerInput {
    pub x: f64,
    pub y: f64,
    pub pressure: f64,
    pub button: i16,
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
}

impl PointerInput {
    pub fn from_event(e: &web_sys::PointerEvent) -> Self {
        Self {
            x: e.offset_x() as f64,
            y: e.offset_y() as f64,
            pressure: e.pressure() as f64,
            button: e.button(),
            shift: e.shift_key(),
            ctrl: e.ctrl_key() || e.meta_key(),
            alt: e.alt_key(),
        }
    }

    pub fn from_wheel(e: &web_sys::WheelEvent) -> Self {
        Self {
            x: e.offset_x() as f64,
            y: e.offset_y() as f64,
            pressure: 0.0,
            button: 0,
            shift: e.shift_key(),
            ctrl: e.ctrl_key() || e.meta_key(),
            alt: e.alt_key(),
        }
    }

    #[inline]
    pub fn position(&self) -> Vector2 {
        Vector2::from_f64(self.x, self.y)
    }
}

pub struct DrawingContext {
    back: Ctx,
    main: Ctx,
    preview: Ctx,
}

impl DrawingContext {
    pub fn new(
        main_canvas: HtmlCanvasElement,
        back_canvas: HtmlCanvasElement,
        preview_canvas: HtmlCanvasElement,
    ) -> Option<DrawingContext> {
        let get_2d_context = |canvas: &HtmlCanvasElement| {
            canvas
                .get_context("2d")
                .ok()?
                .and_then(|c| c.dyn_into::<Ctx>().ok())
        };

        Some(Self {
            main: get_2d_context(&main_canvas)?,
            back: get_2d_context(&back_canvas)?,
            preview: get_2d_context(&preview_canvas)?,
        })
    }

    pub fn back(&self) -> &Ctx {
        &self.back
    }

    pub fn main(&self) -> &Ctx {
        &self.main
    }

    pub fn preview(&self) -> &Ctx {
        &self.preview
    }

    pub fn clear(ctx: &Ctx, size: CanvasSize) {
        let _ = ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        ctx.clear_rect(0.0, 0.0, size.width * size.dpr, size.height * size.dpr);
    }

    pub fn use_screen_space(ctx: &Ctx, size: CanvasSize) {
        let _ = ctx.set_transform(size.dpr, 0.0, 0.0, size.dpr, 0.0, 0.0);
    }

    pub fn use_world_space(ctx: &Ctx, size: CanvasSize, pan: Vector2, zoom: f32) {
        let scale = size.dpr * zoom as f64;
        let _ = ctx.set_transform(
            scale,
            0.0,
            0.0,
            scale,
            size.dpr * pan.x as f64,
            size.dpr * pan.y as f64,
        );
    }
}
