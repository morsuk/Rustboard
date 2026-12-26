use std::cell::OnceCell;
use std::f64::consts::TAU;
use std::rc::Rc;

use web_sys::{CanvasRenderingContext2d, Path2d};

use crate::core::binary::{Reader, Writer};
use crate::core::color::Color;
use crate::core::style::{Capabilities, ObjectStyle};
use crate::core::workspace::{map_point, ObjectRef, WorkspaceObject};
use crate::math::bounding_box::BoundingBox;
use crate::math::vector2::Vector2;

/// A freehand stroke made by the marker tool.
#[derive(Clone)]
pub struct Stroke {
    id: u64,
    points: Vec<Vector2>,
    color: Color,
    width: f32,
    /// 0.0 ..= 1.0
    opacity: f32,
    /// Bounds of the centre line only (no stroke width).
    line_bounds: BoundingBox,
    /// The outline as a browser path, built once and re-used on every redraw
    /// (one call instead of thousands of `line_to`s).
    path: OnceCell<Path2d>,
    /// Flat (butt) line ends, as on a highlighter.
    flat: bool,
}

fn bounds_of(points: &[Vector2]) -> BoundingBox {
    points
        .iter()
        .map(|p| BoundingBox::from_vectors(*p, *p))
        .reduce(|a, b| a.union(b))
        .unwrap_or_default()
}

impl Stroke {
    pub fn new(color: Color, width: f32, opacity: f32, start: Vector2) -> Self {
        Stroke {
            id: 0,
            points: vec![start],
            color,
            width,
            opacity,
            line_bounds: BoundingBox::from_vectors(start, start),
            path: OnceCell::new(),
            flat: false,
        }
    }

    /// Makes this a highlighter-style stroke (flat ends).
    pub fn flat(mut self) -> Self {
        self.flat = true;
        self
    }

    /// Appends a point unless it is closer than `min_distance` to the previous one.
    pub fn push(&mut self, point: Vector2, min_distance: f32) {
        if let Some(last) = self.points.last() {
            if last.distance(point) < min_distance {
                return;
            }
        }
        self.points.push(point);
        self.line_bounds = self.line_bounds.union(BoundingBox::from_vectors(point, point));
        self.path = OnceCell::new();
    }

    fn path(&self) -> &Path2d {
        self.path.get_or_init(|| {
            let path = Path2d::new().expect("Path2D is supported");
            if let Some(first) = self.points.first() {
                path.move_to(first.x as f64, first.y as f64);
                // Quadratic curves through the midpoints give a smooth line.
                for i in 1..self.points.len().saturating_sub(1) {
                    let p = self.points[i];
                    let mid = p.midpoint(self.points[i + 1]);
                    path.quadratic_curve_to(p.x as f64, p.y as f64, mid.x as f64, mid.y as f64);
                }
                if let Some(last) = self.points.last() {
                    path.line_to(last.x as f64, last.y as f64);
                }
            }
            path
        })
    }

    fn with_points(&self, points: Vec<Vector2>) -> ObjectRef {
        Rc::new(Stroke {
            id: self.id,
            line_bounds: bounds_of(&points),
            points,
            color: self.color,
            width: self.width,
            opacity: self.opacity,
            path: OnceCell::new(),
            flat: self.flat,
        })
    }

    pub fn from_parts(parts: &[&str]) -> Option<ObjectRef> {
        // stroke|color|width|opacity|x,y;x,y;...
        if parts.len() < 5 {
            return None;
        }
        let points: Vec<Vector2> = parts[4]
            .split(';')
            .filter_map(|pair| {
                let (x, y) = pair.split_once(',')?;
                Some(Vector2::new(x.parse().ok()?, y.parse().ok()?))
            })
            .collect();
        if points.is_empty() {
            return None;
        }
        Some(Rc::new(Stroke {
            id: 0,
            line_bounds: bounds_of(&points),
            points,
            color: Color::hex(parts[1]).ok()?,
            width: parts[2].parse().ok()?,
            opacity: parts[3].parse().ok()?,
            path: OnceCell::new(),
            flat: parts.get(5) == Some(&"1"),
        }))
    }
}

impl WorkspaceObject for Stroke {
    fn draw(&self, ctx: &CanvasRenderingContext2d) {
        let Some(first) = self.points.first() else { return };
        let color = self.color.to_hex_string();

        ctx.save();
        ctx.set_global_alpha(self.opacity as f64);
        ctx.set_stroke_style_str(&color);
        ctx.set_fill_style_str(&color);
        ctx.set_line_width(self.width as f64);
        ctx.set_line_cap(if self.flat { "butt" } else { "round" });
        ctx.set_line_join("round");

        if self.points.len() == 1 {
            ctx.begin_path();
            let _ = ctx.arc(first.x as f64, first.y as f64, (self.width / 2.0) as f64, 0.0, TAU);
            ctx.fill();
        } else {
            ctx.stroke_with_path(self.path());
        }
        ctx.restore();
    }

    fn bounds(&self) -> BoundingBox {
        self.line_bounds.inflate(Vector2::new(self.width, self.width))
    }

    fn geometry_bounds(&self) -> BoundingBox {
        self.line_bounds
    }

    fn hit_test(&self, point: Vector2, tolerance: f32) -> bool {
        let slack = Vector2::new(tolerance * 2.0, tolerance * 2.0);
        if !self.bounds().inflate(slack).point_intersects(point) {
            return false;
        }
        let reach = self.width / 2.0 + tolerance;
        match self.points.as_slice() {
            [] => false,
            [only] => only.distance(point) <= reach,
            points => points
                .windows(2)
                .any(|s| point.distance_to_segment(s[0], s[1]) <= reach),
        }
    }

    fn translated(&self, delta: Vector2) -> ObjectRef {
        self.with_points(self.points.iter().map(|p| *p + delta).collect())
    }

    fn rotated(&self, angle: f32, center: Vector2) -> ObjectRef {
        self.with_points(self.points.iter().map(|p| p.rotated_around(center, angle)).collect())
    }

    fn resized(&self, from: BoundingBox, to: BoundingBox) -> ObjectRef {
        self.with_points(self.points.iter().map(|p| map_point(*p, from, to)).collect())
    }

    fn style(&self) -> ObjectStyle {
        ObjectStyle {
            color: self.color,
            width: self.width,
            opacity: self.opacity,
            ..ObjectStyle::default()
        }
    }

    fn capabilities(&self) -> Capabilities {
        Capabilities::NONE
    }

    fn with_style(&self, style: ObjectStyle) -> ObjectRef {
        Rc::new(Stroke {
            color: style.color,
            width: style.width.max(0.5),
            opacity: style.opacity.clamp(0.0, 1.0),
            ..self.clone()
        })
    }

    fn id(&self) -> u64 {
        self.id
    }

    fn with_id(&self, id: u64) -> ObjectRef {
        Rc::new(Stroke { id, ..self.clone() })
    }

    fn tag(&self) -> u8 {
        1
    }

    fn write_binary(&self, w: &mut Writer) {
        w.color(self.color);
        w.f32(self.width);
        w.f32(self.opacity);
        w.bool(self.flat);
        w.u32(self.points.len() as u32);
        for p in &self.points {
            w.vec2(*p);
        }
    }
}

impl Stroke {
    pub fn read_binary(r: &mut Reader) -> Option<ObjectRef> {
        let color = r.color()?;
        let width = r.f32()?;
        let opacity = r.f32()?;
        let flat = r.bool()?;
        let n = r.u32()? as usize;
        if n == 0 || n > r.remaining() / 8 {
            return None;
        }
        let mut points = Vec::with_capacity(n);
        for _ in 0..n {
            points.push(r.vec2()?);
        }
        Some(Rc::new(Stroke {
            id: 0,
            line_bounds: bounds_of(&points),
            points,
            color,
            width,
            opacity,
            path: OnceCell::new(),
            flat,
        }))
    }
}
