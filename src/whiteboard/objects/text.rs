//! Text (and sticky notes, and stamps): multi-line text laid out in a rotatable frame.
//! Resizing the frame scales the text.

use std::cell::RefCell;
use std::rc::Rc;

use leptos::prelude::document;
use wasm_bindgen::JsCast;
use web_sys::CanvasRenderingContext2d;

use crate::core::binary::{Reader, Writer};
use crate::core::color::Color;
use crate::core::style::{Capabilities, EditKind, FillPattern, ObjectStyle};
use crate::core::workspace::{ObjectRef, WorkspaceObject};
use crate::math::bounding_box::BoundingBox;
use crate::math::vector2::Vector2;
use crate::whiteboard::objects::editable::{Editable, EditableSpec};
use crate::whiteboard::objects::fill::fill_current_path;
use crate::whiteboard::objects::frame::Frame;

const PAD: f32 = 8.0;
const LINE_HEIGHT: f32 = 1.25;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

impl TextAlign {
    pub const ALL: [TextAlign; 3] = [TextAlign::Left, TextAlign::Center, TextAlign::Right];

    pub fn label(self) -> &'static str {
        match self {
            TextAlign::Left => "Left",
            TextAlign::Center => "Center",
            TextAlign::Right => "Right",
        }
    }

    fn id(self) -> &'static str {
        match self {
            TextAlign::Left => "left",
            TextAlign::Center => "center",
            TextAlign::Right => "right",
        }
    }

    fn byte(self) -> u8 {
        match self {
            TextAlign::Left => 0,
            TextAlign::Center => 1,
            TextAlign::Right => 2,
        }
    }

    fn from_byte(byte: u8) -> TextAlign {
        match byte {
            1 => TextAlign::Center,
            2 => TextAlign::Right,
            _ => TextAlign::Left,
        }
    }

    fn from_id(id: &str) -> TextAlign {
        match id {
            "center" => TextAlign::Center,
            "right" => TextAlign::Right,
            _ => TextAlign::Left,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontFamily {
    Sans,
    Serif,
    Mono,
    Hand,
}

impl FontFamily {
    pub const ALL: [FontFamily; 4] = [FontFamily::Sans, FontFamily::Serif, FontFamily::Mono, FontFamily::Hand];

    pub fn label(self) -> &'static str {
        match self {
            FontFamily::Sans => "Sans",
            FontFamily::Serif => "Serif",
            FontFamily::Mono => "Mono",
            FontFamily::Hand => "Handwritten",
        }
    }

    fn id(self) -> &'static str {
        match self {
            FontFamily::Sans => "sans",
            FontFamily::Serif => "serif",
            FontFamily::Mono => "mono",
            FontFamily::Hand => "hand",
        }
    }

    fn byte(self) -> u8 {
        Self::ALL.iter().position(|f| *f == self).unwrap_or(0) as u8
    }

    fn from_byte(byte: u8) -> FontFamily {
        Self::ALL.get(byte as usize).copied().unwrap_or(FontFamily::Sans)
    }

    fn from_id(id: &str) -> FontFamily {
        match id {
            "serif" => FontFamily::Serif,
            "mono" => FontFamily::Mono,
            "hand" => FontFamily::Hand,
            _ => FontFamily::Sans,
        }
    }

    fn css(self) -> &'static str {
        match self {
            FontFamily::Sans => "system-ui, 'Segoe UI', Roboto, sans-serif",
            FontFamily::Serif => "Georgia, 'Times New Roman', serif",
            FontFamily::Mono => "ui-monospace, Consolas, 'DejaVu Sans Mono', monospace",
            FontFamily::Hand => "'Segoe Print', 'Bradley Hand', 'Comic Sans MS', 'Comic Neue', cursive",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TextSpec {
    pub text: String,
    /// Font size in board units (before the object is scaled).
    pub size: f32,
    pub bold: bool,
    pub italic: bool,
    pub align: TextAlign,
    pub font: FontFamily,
}

impl Default for TextSpec {
    fn default() -> Self {
        TextSpec {
            text: String::new(),
            size: 28.0,
            bold: false,
            italic: false,
            align: TextAlign::Left,
            font: FontFamily::Sans,
        }
    }
}

impl TextSpec {
    /// CSS `font` shorthand for this text (also used by the dialog preview).
    pub fn css_font(&self, size: f32) -> String {
        format!(
            "{}{}{}px {}",
            if self.italic { "italic " } else { "" },
            if self.bold { "700 " } else { "400 " },
            size,
            self.font.css()
        )
    }

    fn lines(&self) -> Vec<&str> {
        self.text.split('\n').collect()
    }
}

thread_local! {
    static MEASURE: RefCell<Option<CanvasRenderingContext2d>> = const { RefCell::new(None) };
}

/// Width of `text` in `font`, measured on a hidden canvas.
fn measure_width(font: &str, text: &str, size: f32) -> f32 {
    MEASURE.with(|cell| {
        let mut cell = cell.borrow_mut();
        if cell.is_none() {
            *cell = document()
                .create_element("canvas")
                .ok()
                .and_then(|c| c.dyn_into::<web_sys::HtmlCanvasElement>().ok())
                .and_then(|c| c.get_context("2d").ok().flatten())
                .and_then(|c| c.dyn_into::<CanvasRenderingContext2d>().ok());
        }
        match cell.as_ref() {
            Some(ctx) => {
                ctx.set_font(font);
                ctx.measure_text(text)
                    .map(|m| m.width() as f32)
                    .unwrap_or(text.chars().count() as f32 * size * 0.55)
            }
            None => text.chars().count() as f32 * size * 0.55,
        }
    })
}

fn natural_size(spec: &TextSpec) -> Vector2 {
    let font = spec.css_font(spec.size);
    let width = spec
        .lines()
        .iter()
        .map(|l| measure_width(&font, l, spec.size))
        .fold(0.0f32, f32::max)
        .max(spec.size);
    let height = (spec.lines().len() as f32 * spec.size * LINE_HEIGHT).max(spec.size);
    Vector2::new(width + PAD * 2.0, height + PAD * 2.0)
}

#[derive(Clone)]
pub struct TextObject {
    id: u64,
    spec: TextSpec,
    style: ObjectStyle,
    frame: Frame,
    /// Size of the text at scale 1.
    natural: Vector2,
}

impl TextObject {
    pub fn new(spec: TextSpec, style: ObjectStyle, frame: Frame) -> Self {
        let natural = natural_size(&spec);
        TextObject { id: 0, spec, style, frame, natural }
    }

    /// Text centred on `center`, drawn `scale` times its natural size.
    pub fn placed(spec: TextSpec, style: ObjectStyle, center: Vector2, scale: f32) -> Self {
        let natural = natural_size(&spec);
        TextObject {
            id: 0,
            spec,
            style,
            frame: Frame::centered(center, natural * scale),
            natural,
        }
    }

    pub fn with_rotation(mut self, rotation: f32) -> Self {
        self.frame.rotation = rotation;
        self
    }

    fn scale(&self) -> f32 {
        (self.frame.bbox.width() / self.natural.x)
            .min(self.frame.bbox.height() / self.natural.y)
            .max(0.01)
    }

    pub fn from_parts(parts: &[&str]) -> Option<ObjectRef> {
        // text|enc|size|bold|italic|align|font|color|opacity|fill|pattern|gap|x0|y0|x1|y1|rotation
        if parts.len() < 17 {
            return None;
        }
        let number = |i: usize| parts[i].parse::<f32>().ok();
        let text = js_sys::decode_uri_component(parts[1]).ok().map(String::from)?;
        let spec = TextSpec {
            text,
            size: number(2)?,
            bold: parts[3] == "1",
            italic: parts[4] == "1",
            align: TextAlign::from_id(parts[5]),
            font: FontFamily::from_id(parts[6]),
        };
        let style = ObjectStyle {
            color: Color::hex(parts[7]).ok()?,
            opacity: number(8)?,
            fill: if parts[9] == "-" { None } else { Some(Color::hex(parts[9]).ok()?) },
            fill_pattern: FillPattern::from_id(parts[10]),
            hatch_gap: number(11)?,
            ..ObjectStyle::default()
        };
        let frame = Frame::new(BoundingBox::from_values(number(12)?, number(13)?, number(14)?, number(15)?))
            .with_rotation(number(16)?);
        Some(Rc::new(TextObject::new(spec, style, frame)))
    }
}

impl WorkspaceObject for TextObject {
    fn draw(&self, ctx: &CanvasRenderingContext2d) {
        let b = self.frame.bbox;
        let style = &self.style;

        ctx.save();
        self.frame.apply(ctx);
        ctx.set_global_alpha(style.opacity as f64);

        if let Some(fill) = style.fill {
            ctx.begin_path();
            ctx.rect(b.x0 as f64, b.y0 as f64, b.width() as f64, b.height() as f64);
            fill_current_path(ctx, fill, style.fill_pattern, style.hatch_gap, b);
        }

        let s = self.scale();
        let ox = b.x0 + (b.width() - self.natural.x * s) / 2.0;
        let oy = b.y0 + (b.height() - self.natural.y * s) / 2.0;
        let _ = ctx.translate(ox as f64, oy as f64);
        let _ = ctx.scale(s as f64, s as f64);

        ctx.set_font(&self.spec.css_font(self.spec.size));
        ctx.set_fill_style_str(&style.color.to_hex_string());
        ctx.set_text_baseline("top");
        let (anchor_x, align) = match self.spec.align {
            TextAlign::Left => (PAD, "left"),
            TextAlign::Center => (self.natural.x / 2.0, "center"),
            TextAlign::Right => (self.natural.x - PAD, "right"),
        };
        ctx.set_text_align(align);
        let line_height = self.spec.size * LINE_HEIGHT;
        for (i, line) in self.spec.lines().iter().enumerate() {
            let y = PAD + i as f32 * line_height + (line_height - self.spec.size) / 2.0;
            let _ = ctx.fill_text(line, anchor_x as f64, y as f64);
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
        Rc::new(TextObject { frame: self.frame.translated(delta), ..self.clone() })
    }

    fn rotated(&self, angle: f32, center: Vector2) -> ObjectRef {
        Rc::new(TextObject { frame: self.frame.rotated(angle, center), ..self.clone() })
    }

    fn resized(&self, from: BoundingBox, to: BoundingBox) -> ObjectRef {
        Rc::new(TextObject { frame: self.frame.resized(from, to), ..self.clone() })
    }

    fn style(&self) -> ObjectStyle {
        self.style
    }

    fn capabilities(&self) -> Capabilities {
        Capabilities { fill: true, dash: false, corners: false, edit: EditKind::Text }
    }

    fn with_style(&self, new: ObjectStyle) -> ObjectRef {
        Rc::new(TextObject {
            style: ObjectStyle { opacity: new.opacity.clamp(0.0, 1.0), ..new },
            ..self.clone()
        })
    }

    fn editable(&self) -> Option<Editable> {
        Some(Editable { spec: EditableSpec::Text(self.spec.clone()), frame: self.frame, scale: self.scale() })
    }

    fn id(&self) -> u64 {
        self.id
    }

    fn with_id(&self, id: u64) -> ObjectRef {
        Rc::new(TextObject { id, ..self.clone() })
    }

    fn tag(&self) -> u8 {
        6
    }

    fn write_binary(&self, w: &mut Writer) {
        let s = &self.spec;
        w.str(&s.text);
        w.f32(s.size);
        w.bool(s.bold);
        w.bool(s.italic);
        w.u8(s.align.byte());
        w.u8(s.font.byte());
        w.style(&self.style);
        w.frame(&self.frame);
    }
}

impl TextObject {
    pub fn read_binary(r: &mut Reader) -> Option<ObjectRef> {
        let spec = TextSpec {
            text: r.str()?,
            size: r.f32()?,
            bold: r.bool()?,
            italic: r.bool()?,
            align: TextAlign::from_byte(r.u8()?),
            font: FontFamily::from_byte(r.u8()?),
        };
        let style = r.style()?;
        let frame = r.frame()?;
        Some(Rc::new(TextObject::new(spec, style, frame)))
    }
}
