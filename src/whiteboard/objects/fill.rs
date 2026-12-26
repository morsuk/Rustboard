use web_sys::CanvasRenderingContext2d;

use crate::core::color::Color;
use crate::core::style::FillPattern;
use crate::math::bounding_box::BoundingBox;

pub fn set_dash(ctx: &CanvasRenderingContext2d, pattern: &[f64]) {
    let array = js_sys::Array::new();
    for value in pattern {
        array.push(&wasm_bindgen::JsValue::from_f64(*value));
    }
    let _ = ctx.set_line_dash(&array);
}

/// Fills the *current path* with a solid colour or a hatch pattern.
/// The current path is consumed by hatching, so retrace it before stroking.
pub fn fill_current_path(ctx: &CanvasRenderingContext2d, color: Color, pattern: FillPattern, gap: f32, bounds: BoundingBox) {
    let css = color.to_hex_string();
    match pattern {
        FillPattern::Solid => {
            ctx.set_fill_style_str(&css);
            ctx.fill();
        }
        FillPattern::Hatch | FillPattern::Cross => {
            let mut gap = gap.max(2.0);
            let (x0, y0) = (bounds.x0 as f64, bounds.y0 as f64);
            let (x1, y1) = (bounds.x1 as f64, bounds.y1 as f64);
            let (w, h) = (x1 - x0, y1 - y0);
            // Never emit an absurd number of lines for huge shapes.
            while (w + h) / gap as f64 > 1500.0 {
                gap *= 2.0;
            }
            let gap = gap as f64;

            ctx.save();
            ctx.clip();
            ctx.set_stroke_style_str(&css);
            ctx.set_line_width((gap * 0.12).clamp(0.8, 3.0));
            ctx.set_line_cap("butt");
            set_dash(ctx, &[]);
            ctx.begin_path();
            let mut t = -h;
            while t <= w {
                ctx.move_to(x0 + t, y1);
                ctx.line_to(x0 + t + h, y0);
                if pattern == FillPattern::Cross {
                    ctx.move_to(x0 + t, y0);
                    ctx.line_to(x0 + t + h, y1);
                }
                t += gap;
            }
            ctx.stroke();
            ctx.restore();
        }
    }
}
