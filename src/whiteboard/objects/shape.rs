use std::f64::consts::TAU;
use std::rc::Rc;

use web_sys::CanvasRenderingContext2d;

use crate::core::binary::{Reader, Writer};
use crate::core::color::Color;
use crate::core::style::{Capabilities, DashStyle, FillPattern, ObjectStyle};
use crate::whiteboard::objects::fill::{fill_current_path, set_dash};
use crate::whiteboard::objects::frame::Frame;
use crate::core::workspace::{map_point, ObjectRef, WorkspaceObject};
use crate::math::bounding_box::BoundingBox;
use crate::math::vector2::Vector2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShapeKind {
    Line,
    Arrow,
    Rectangle,
    Ellipse,
    Diamond,
    /// A measuring line with end ticks and its length written next to it.
    Dimension,
}

impl ShapeKind {
    fn id(self) -> &'static str {
        match self {
            ShapeKind::Line => "line",
            ShapeKind::Arrow => "arrow",
            ShapeKind::Rectangle => "rect",
            ShapeKind::Ellipse => "ellipse",
            ShapeKind::Diamond => "diamond",
            ShapeKind::Dimension => "dimension",
        }
    }

    fn byte(self) -> u8 {
        match self {
            ShapeKind::Line => 0,
            ShapeKind::Arrow => 1,
            ShapeKind::Rectangle => 2,
            ShapeKind::Ellipse => 3,
            ShapeKind::Diamond => 4,
            ShapeKind::Dimension => 5,
        }
    }

    fn from_byte(byte: u8) -> Option<ShapeKind> {
        Some(match byte {
            0 => ShapeKind::Line,
            1 => ShapeKind::Arrow,
            2 => ShapeKind::Rectangle,
            3 => ShapeKind::Ellipse,
            4 => ShapeKind::Diamond,
            5 => ShapeKind::Dimension,
            _ => return None,
        })
    }

    fn from_id(id: &str) -> Option<ShapeKind> {
        Some(match id {
            "line" => ShapeKind::Line,
            "arrow" => ShapeKind::Arrow,
            "rect" => ShapeKind::Rectangle,
            "ellipse" => ShapeKind::Ellipse,
            "diamond" => ShapeKind::Diamond,
            "dimension" => ShapeKind::Dimension,
            _ => return None,
        })
    }

    pub fn is_linear(self) -> bool {
        matches!(self, ShapeKind::Line | ShapeKind::Arrow | ShapeKind::Dimension)
    }
}

/// A line, arrow, rectangle, ellipse or diamond defined by two corner points.
#[derive(Clone)]
pub struct ShapeObject {
    id: u64,
    kind: ShapeKind,
    start: Vector2,
    end: Vector2,
    style: ObjectStyle,
    /// Radians; only used by rectangle / ellipse / diamond (lines rotate their end points).
    rotation: f32,
}

impl ShapeObject {
    pub fn new(kind: ShapeKind, start: Vector2, style: ObjectStyle) -> Self {
        ShapeObject { id: 0, kind, start, end: start, style, rotation: 0.0 }
    }

    pub fn start(&self) -> Vector2 {
        self.start
    }

    pub fn set_end(&mut self, end: Vector2) {
        self.end = end;
    }

    /// Too small to be worth keeping (a click without a drag).
    pub fn is_degenerate(&self) -> bool {
        self.start.distance(self.end) < 1.0
    }

    fn rect(&self) -> BoundingBox {
        BoundingBox::from_vectors(self.start, self.end)
    }

    fn frame(&self) -> Frame {
        Frame::new(self.rect()).with_rotation(self.rotation)
    }

    /// Sets start / end from a frame (used after rotating or resizing box shapes).
    fn with_frame(&self, frame: Frame) -> ObjectRef {
        Rc::new(ShapeObject {
            start: Vector2::new(frame.bbox.x0, frame.bbox.y0),
            end: Vector2::new(frame.bbox.x1, frame.bbox.y1),
            rotation: frame.rotation,
            ..self.clone()
        })
    }

    fn head_length(&self) -> f32 {
        (self.style.width * 4.0).max(12.0)
    }

    fn filled(&self) -> bool {
        self.style.fill.is_some() && !self.kind.is_linear()
    }

    pub fn from_parts(parts: &[&str]) -> Option<ObjectRef> {
        // shape|kind|x0|y0|x1|y1|color|width|opacity|fill|dash|corner
        if parts.len() < 12 {
            return None;
        }
        let number = |i: usize| parts[i].parse::<f32>().ok();
        let fill = if parts[9] == "-" { None } else { Some(Color::hex(parts[9]).ok()?) };
        Some(Rc::new(ShapeObject {
            id: 0,
            kind: ShapeKind::from_id(parts[1])?,
            start: Vector2::new(number(2)?, number(3)?),
            end: Vector2::new(number(4)?, number(5)?),
            style: ObjectStyle {
                color: Color::hex(parts[6]).ok()?,
                width: number(7)?,
                opacity: number(8)?,
                fill,
                dash: DashStyle::from_id(parts[10]),
                corner_radius: number(11)?,
                fill_pattern: parts.get(12).map(|p| FillPattern::from_id(p)).unwrap_or(FillPattern::Solid),
                hatch_gap: parts.get(13).and_then(|g| g.parse().ok()).unwrap_or(8.0),
            },
            rotation: parts.get(14).and_then(|r| r.parse().ok()).unwrap_or(0.0),
        }))
    }

    /// Builds the outline as the current path (no stroking / filling).
    fn trace_path(&self, ctx: &CanvasRenderingContext2d) {
        let r = self.rect();
        ctx.begin_path();
        match self.kind {
            ShapeKind::Line | ShapeKind::Arrow | ShapeKind::Dimension => {
                ctx.move_to(self.start.x as f64, self.start.y as f64);
                ctx.line_to(self.end.x as f64, self.end.y as f64);
            }
            ShapeKind::Rectangle => Self::rounded_rect_path(ctx, r, self.style.corner_radius),
            ShapeKind::Ellipse => {
                let c = r.center();
                let _ = ctx.ellipse(
                    c.x as f64,
                    c.y as f64,
                    (r.width() / 2.0) as f64,
                    (r.height() / 2.0) as f64,
                    0.0,
                    0.0,
                    TAU,
                );
            }
            ShapeKind::Diamond => {
                let c = r.center();
                ctx.move_to(c.x as f64, r.y0 as f64);
                ctx.line_to(r.x1 as f64, c.y as f64);
                ctx.line_to(c.x as f64, r.y1 as f64);
                ctx.line_to(r.x0 as f64, c.y as f64);
                ctx.close_path();
            }
        }
    }

    /// End ticks and the length label of a Dimension.
    fn draw_dimension_extras(&self, ctx: &CanvasRenderingContext2d) {
        set_dash(ctx, &[]);
        let direction = (self.end - self.start).normalized();
        let normal = Vector2::new(-direction.y, direction.x);
        let tick = 7.0 + self.style.width;
        ctx.begin_path();
        for end in [self.start, self.end] {
            let (a, b) = (end - normal * tick, end + normal * tick);
            ctx.move_to(a.x as f64, a.y as f64);
            ctx.line_to(b.x as f64, b.y as f64);
        }
        ctx.stroke();

        // Length in "units" (one unit = one grid cell).
        let length = self.start.distance(self.end) / 25.0;
        let text = format!("{length:.1}");
        let mid = self.start.midpoint(self.end);
        let mut angle = (self.end.y - self.start.y).atan2(self.end.x - self.start.x);
        if angle.abs() > std::f32::consts::FRAC_PI_2 {
            angle += std::f32::consts::PI; // keep the text upright
        }
        ctx.save();
        let _ = ctx.translate(mid.x as f64, mid.y as f64);
        let _ = ctx.rotate(angle as f64);
        ctx.set_font("600 14px system-ui, sans-serif");
        ctx.set_text_align("center");
        ctx.set_text_baseline("middle");
        let width = text.chars().count() as f64 * 8.0 + 10.0;
        let offset = -(tick as f64) - 12.0;
        ctx.set_fill_style_str("rgba(255,255,255,0.9)");
        ctx.fill_rect(-width / 2.0, offset - 10.0, width, 20.0);
        ctx.set_fill_style_str(&self.style.color.to_hex_string());
        let _ = ctx.fill_text(&text, 0.0, offset);
        ctx.restore();
    }

    fn rounded_rect_path(ctx: &CanvasRenderingContext2d, r: BoundingBox, radius: f32) {
        let (x, y, w, h) = (r.x0 as f64, r.y0 as f64, r.width() as f64, r.height() as f64);
        let radius = (radius as f64).min(w / 2.0).min(h / 2.0);
        if radius < 0.5 {
            ctx.rect(x, y, w, h);
            return;
        }
        ctx.move_to(x + radius, y);
        let _ = ctx.arc_to(x + w, y, x + w, y + h, radius);
        let _ = ctx.arc_to(x + w, y + h, x, y + h, radius);
        let _ = ctx.arc_to(x, y + h, x, y, radius);
        let _ = ctx.arc_to(x, y, x + w, y, radius);
        ctx.close_path();
    }
}

impl WorkspaceObject for ShapeObject {
    fn draw(&self, ctx: &CanvasRenderingContext2d) {
        let style = &self.style;

        ctx.save();
        if !self.kind.is_linear() {
            self.frame().apply(ctx);
        }
        ctx.set_global_alpha(style.opacity as f64);
        ctx.set_line_cap("round");
        ctx.set_line_join("round");

        if self.filled() {
            if let Some(fill) = style.fill {
                self.trace_path(ctx);
                fill_current_path(ctx, fill, style.fill_pattern, style.hatch_gap, self.rect());
            }
        }

        ctx.set_stroke_style_str(&style.color.to_hex_string());
        ctx.set_line_width(style.width as f64);
        ctx.set_line_cap("round");
        self.trace_path(ctx);
        set_dash(ctx, &style.dash.pattern(style.width));
        ctx.stroke();

        if self.kind == ShapeKind::Arrow && !self.is_degenerate() {
            // Arrow head: always solid.
            set_dash(ctx, &[]);
            let direction = self.end - self.start;
            let angle = direction.y.atan2(direction.x);
            let length = self.head_length();
            ctx.begin_path();
            for side in [-1.0f32, 1.0] {
                let a = angle + std::f32::consts::PI + side * 0.5;
                let tip = self.end + Vector2::new(a.cos() * length, a.sin() * length);
                ctx.move_to(self.end.x as f64, self.end.y as f64);
                ctx.line_to(tip.x as f64, tip.y as f64);
            }
            ctx.stroke();
        }

        if self.kind == ShapeKind::Dimension && !self.is_degenerate() {
            self.draw_dimension_extras(ctx);
        }
        ctx.restore();
    }

    fn bounds(&self) -> BoundingBox {
        let extra = match self.kind {
            ShapeKind::Arrow => self.head_length(),
            ShapeKind::Dimension => 30.0,
            _ => 0.0,
        };
        self.geometry_bounds()
            .inflate(Vector2::new(self.style.width + extra * 2.0, self.style.width + extra * 2.0))
    }

    fn geometry_bounds(&self) -> BoundingBox {
        if self.kind.is_linear() {
            self.rect()
        } else {
            self.frame().aabb()
        }
    }

    fn hit_test(&self, point: Vector2, tolerance: f32) -> bool {
        let point = if self.kind.is_linear() { point } else { self.frame().to_local(point) };
        let reach = self.style.width / 2.0 + tolerance;
        let grow = Vector2::new(reach * 2.0, reach * 2.0);
        let r = self.rect();
        match self.kind {
            ShapeKind::Line | ShapeKind::Arrow | ShapeKind::Dimension => point.distance_to_segment(self.start, self.end) <= reach,
            ShapeKind::Rectangle => {
                if !r.inflate(grow).point_intersects(point) {
                    return false;
                }
                if self.filled() {
                    return true;
                }
                // Outline only: inside the outer box but not the inner one.
                !r.inflate(-grow).point_in_bound(point)
            }
            ShapeKind::Ellipse | ShapeKind::Diamond => {
                let c = r.center();
                let rx = r.width() / 2.0;
                let ry = r.height() / 2.0;
                if rx < 1e-3 || ry < 1e-3 {
                    return r.inflate(grow).point_intersects(point);
                }
                let nx = (point.x - c.x) / rx;
                let ny = (point.y - c.y) / ry;
                let distance = if self.kind == ShapeKind::Ellipse {
                    (nx * nx + ny * ny).sqrt()
                } else {
                    nx.abs() + ny.abs()
                };
                let slack = reach / rx.min(ry) * if self.kind == ShapeKind::Diamond { 1.5 } else { 1.0 };
                if self.filled() {
                    distance <= 1.0 + slack
                } else {
                    (distance - 1.0).abs() <= slack
                }
            }
        }
    }

    fn translated(&self, delta: Vector2) -> ObjectRef {
        Rc::new(ShapeObject {
            start: self.start + delta,
            end: self.end + delta,
            ..self.clone()
        })
    }

    fn rotated(&self, angle: f32, center: Vector2) -> ObjectRef {
        if self.kind.is_linear() {
            Rc::new(ShapeObject {
                start: self.start.rotated_around(center, angle),
                end: self.end.rotated_around(center, angle),
                ..self.clone()
            })
        } else {
            self.with_frame(self.frame().rotated(angle, center))
        }
    }

    fn resized(&self, from: BoundingBox, to: BoundingBox) -> ObjectRef {
        if self.kind.is_linear() {
            Rc::new(ShapeObject {
                start: map_point(self.start, from, to),
                end: map_point(self.end, from, to),
                ..self.clone()
            })
        } else {
            self.with_frame(self.frame().resized(from, to))
        }
    }

    fn style(&self) -> ObjectStyle {
        self.style
    }

    fn capabilities(&self) -> Capabilities {
        Capabilities {
            fill: !self.kind.is_linear(),
            dash: true,
            corners: self.kind == ShapeKind::Rectangle,
            ..Capabilities::NONE
        }
    }

    fn with_style(&self, style: ObjectStyle) -> ObjectRef {
        Rc::new(ShapeObject {
            style: ObjectStyle {
                width: style.width.max(0.5),
                opacity: style.opacity.clamp(0.0, 1.0),
                corner_radius: style.corner_radius.max(0.0),
                ..style
            },
            ..self.clone()
        })
    }

    fn id(&self) -> u64 {
        self.id
    }

    fn with_id(&self, id: u64) -> ObjectRef {
        Rc::new(ShapeObject { id, ..self.clone() })
    }

    fn tag(&self) -> u8 {
        2
    }

    fn write_binary(&self, w: &mut Writer) {
        w.u8(self.kind.byte());
        w.vec2(self.start);
        w.vec2(self.end);
        w.style(&self.style);
        w.f32(self.rotation);
    }
}

impl ShapeObject {
    pub fn read_binary(r: &mut Reader) -> Option<ObjectRef> {
        Some(Rc::new(ShapeObject {
            id: 0,
            kind: ShapeKind::from_byte(r.u8()?)?,
            start: r.vec2()?,
            end: r.vec2()?,
            style: r.style()?,
            rotation: r.f32()?,
        }))
    }
}
