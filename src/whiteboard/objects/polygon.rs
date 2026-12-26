//! Generated polygons: regular / irregular / right-angled, with optional inscribed and
//! circumscribed circles, per-side colour and dash style, and labelled vertices.
//!
//! The object stores only its *recipe* ([`PolygonSpec`]) plus a bounding box. The vertices are
//! regenerated deterministically (seeded) in the unit square and stretched onto the box, so
//! moving and resizing the object is trivial and the polygon can be re-opened in the generator.

use std::f32::consts::{PI, TAU};
use std::rc::Rc;

use web_sys::CanvasRenderingContext2d;

use crate::core::binary::{Reader, Writer};
use crate::core::color::Color;
use crate::core::style::{Capabilities, DashStyle, EditKind, FillPattern, ObjectStyle};
use crate::core::workspace::{ObjectRef, WorkspaceObject};
use crate::math::bounding_box::BoundingBox;
use crate::math::vector2::Vector2;
use crate::whiteboard::objects::editable::{Editable, EditableSpec};
use crate::whiteboard::objects::fill::{fill_current_path, set_dash};
use crate::whiteboard::objects::frame::Frame;

pub const MIN_SIDES: usize = 3;
pub const MAX_SIDES: usize = 24;
const LABEL_SIZE: f64 = 16.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CircleMode {
    None,
    Inscribed,
    Circumscribed,
    Both,
}

impl CircleMode {
    pub const ALL: [CircleMode; 4] = [
        CircleMode::None,
        CircleMode::Inscribed,
        CircleMode::Circumscribed,
        CircleMode::Both,
    ];

    pub fn label(self) -> &'static str {
        match self {
            CircleMode::None => "None",
            CircleMode::Inscribed => "Inscribed",
            CircleMode::Circumscribed => "Circumscribed",
            CircleMode::Both => "Both",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            CircleMode::None => "none",
            CircleMode::Inscribed => "in",
            CircleMode::Circumscribed => "circum",
            CircleMode::Both => "both",
        }
    }

    pub fn byte(self) -> u8 {
        match self {
            CircleMode::None => 0,
            CircleMode::Inscribed => 1,
            CircleMode::Circumscribed => 2,
            CircleMode::Both => 3,
        }
    }

    pub fn from_byte(byte: u8) -> CircleMode {
        match byte {
            1 => CircleMode::Inscribed,
            2 => CircleMode::Circumscribed,
            3 => CircleMode::Both,
            _ => CircleMode::None,
        }
    }

    pub fn from_id(id: &str) -> CircleMode {
        match id {
            "in" => CircleMode::Inscribed,
            "circum" => CircleMode::Circumscribed,
            "both" => CircleMode::Both,
            _ => CircleMode::None,
        }
    }

    pub fn has_inscribed(self) -> bool {
        matches!(self, CircleMode::Inscribed | CircleMode::Both)
    }

    pub fn has_circumscribed(self) -> bool {
        matches!(self, CircleMode::Circumscribed | CircleMode::Both)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EdgeStyle {
    pub color: Color,
    pub dash: DashStyle,
}

impl Default for EdgeStyle {
    fn default() -> Self {
        EdgeStyle { color: Color::BLACK, dash: DashStyle::Solid }
    }
}

/// Everything the generator modal edits.
#[derive(Clone, Debug, PartialEq)]
pub struct PolygonSpec {
    pub sides: usize,
    pub regular: bool,
    /// Irregular polygons only: one right angle at vertex A.
    pub right_angle: bool,
    pub circle: CircleMode,
    /// Drives the irregular shapes; "Randomize" picks a new one.
    pub seed: u32,
    pub show_labels: bool,
    /// Custom vertex labels; an empty entry means "automatic" (A, B, C, ...).
    pub labels: Vec<String>,
    /// Edge `i` runs from vertex `i` to vertex `i + 1`.
    pub edges: Vec<EdgeStyle>,
    pub circle_color: Color,
    pub circle_dash: DashStyle,
}

impl Default for PolygonSpec {
    fn default() -> Self {
        let sides = 5;
        PolygonSpec {
            sides,
            regular: true,
            right_angle: false,
            circle: CircleMode::None,
            seed: 7,
            show_labels: true,
            labels: vec![String::new(); sides],
            edges: vec![EdgeStyle::default(); sides],
            circle_color: Color::rgb(0x86, 0x8e, 0x96),
            circle_dash: DashStyle::Dashed,
        }
    }
}

pub fn auto_label(index: usize) -> String {
    let letter = (b'A' + (index % 26) as u8) as char;
    if index < 26 {
        letter.to_string()
    } else {
        format!("{}{}", letter, index / 26)
    }
}

/// Removes characters that would break the save format.
pub fn sanitize_label(text: &str) -> String {
    text.chars()
        .filter(|c| !matches!(c, ',' | ';' | '|' | '\n' | '\r'))
        .take(8)
        .collect()
}

impl PolygonSpec {
    /// Changes the number of sides, keeping existing labels and edge styles.
    pub fn set_sides(&mut self, sides: usize) {
        let sides = sides.clamp(MIN_SIDES, MAX_SIDES);
        self.sides = sides;
        let last_edge = self.edges.last().copied().unwrap_or_default();
        self.edges.resize(sides, last_edge);
        self.labels.resize(sides, String::new());
    }

    pub fn vertex_label(&self, index: usize) -> String {
        match self.labels.get(index) {
            Some(custom) if !custom.trim().is_empty() => custom.trim().to_string(),
            _ => auto_label(index),
        }
    }

    pub fn side_name(&self, index: usize) -> String {
        format!(
            "{}{}",
            self.vertex_label(index),
            self.vertex_label((index + 1) % self.sides.max(1))
        )
    }

    /// Makes sure `labels` and `edges` match `sides`.
    fn normalized(mut self) -> PolygonSpec {
        let sides = self.sides;
        self.set_sides(sides);
        self
    }
}

// ---------------------------------------------------------------- geometry

#[derive(Clone, Copy, Debug)]
pub struct EllipseShape {
    pub center: Vector2,
    pub radius: Vector2,
}

#[derive(Clone, Debug)]
pub struct PolygonGeometry {
    /// Vertices in the unit square.
    pub points: Vec<Vector2>,
    pub circumcircle: EllipseShape,
    pub incircle: EllipseShape,
    /// Width / height of the generated figure (generation units), for aspect ratio.
    pub aspect: Vector2,
}

struct Rng(u32);

impl Rng {
    fn new(seed: u32) -> Rng {
        Rng(seed.wrapping_mul(2654435761).wrapping_add(0x9e3779b9) | 1)
    }

    /// 0.0 ..< 1.0
    fn next(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }
}

fn on_circle(angle: f32) -> Vector2 {
    Vector2::new(angle.cos(), angle.sin())
}

/// Vertices on the unit circle at unequal angles: always cyclic, so the circumscribed circle is exact.
fn irregular_points(n: usize, rng: &mut Rng) -> Vec<Vector2> {
    let gaps: Vec<f32> = (0..n).map(|_| 0.55 + rng.next() * 0.9).collect();
    let total: f32 = gaps.iter().sum();
    let mut angle = -PI / 2.0;
    let mut points = Vec::with_capacity(n);
    for gap in gaps {
        points.push(on_circle(angle));
        angle += gap / total * TAU;
    }
    points
}

/// Right angle at vertex A: B and Z are opposite ends of a diameter (Thales), the rest lie on the other arc.
fn right_angle_points(n: usize, rng: &mut Rng) -> Vec<Vector2> {
    let beta = (rng.next() - 0.5) * 100f32.to_radians();
    let middle = n - 3;
    let mut points = vec![on_circle(-PI / 2.0), on_circle(beta)];
    for k in 0..middle {
        let step = PI / (middle + 1) as f32;
        let jitter = (rng.next() - 0.5) * 0.5 * step;
        points.push(on_circle(beta + step * (k + 1) as f32 + jitter));
    }
    points.push(on_circle(beta + PI));
    points
}

/// Largest circle inside a convex polygon (counter-clockwise in coordinate space).
fn largest_inscribed_circle(points: &[Vector2]) -> (Vector2, f32) {
    let n = points.len();
    let clearance = |p: Vector2| -> f32 {
        (0..n)
            .map(|i| {
                let a = points[i];
                let b = points[(i + 1) % n];
                let edge = b - a;
                let to_p = p - a;
                (edge.x * to_p.y - edge.y * to_p.x) / edge.magnitude().max(1e-6)
            })
            .fold(f32::MAX, f32::min)
    };
    let mut center = points.iter().fold(Vector2::ZERO, |acc, p| acc + *p) / n as f32;
    let mut best = clearance(center);
    let mut step = 0.3;
    for _ in 0..200 {
        let mut improved = false;
        for k in 0..8 {
            let angle = k as f32 * TAU / 8.0;
            let candidate = center + on_circle(angle) * step;
            let value = clearance(candidate);
            if value > best {
                best = value;
                center = candidate;
                improved = true;
            }
        }
        if !improved {
            step *= 0.5;
            if step < 1e-4 {
                break;
            }
        }
    }
    (center, best.max(0.0))
}

pub fn generate(spec: &PolygonSpec) -> PolygonGeometry {
    let n = spec.sides.clamp(MIN_SIDES, MAX_SIDES);
    let mut rng = Rng::new(spec.seed);

    let points: Vec<Vector2> = if spec.regular {
        (0..n).map(|k| on_circle(-PI / 2.0 + TAU * k as f32 / n as f32)).collect()
    } else if spec.right_angle {
        right_angle_points(n, &mut rng)
    } else {
        irregular_points(n, &mut rng)
    };

    // Every construction above is inscribed in the unit circle.
    let circumcircle = (Vector2::ZERO, 1.0f32);
    let incircle = if spec.regular {
        (Vector2::ZERO, (PI / n as f32).cos())
    } else {
        largest_inscribed_circle(&points)
    };

    // Bounds of everything that will be drawn, then normalise to the unit square.
    let mut bounds = points
        .iter()
        .map(|p| BoundingBox::from_vectors(*p, *p))
        .reduce(|a, b| a.union(b))
        .unwrap_or_default();
    if spec.circle.has_circumscribed() {
        let c = BoundingBox::from_vectors(Vector2::new(-1.0, -1.0), Vector2::new(1.0, 1.0));
        bounds = bounds.union(c);
    }
    let size = Vector2::new(bounds.width().max(1e-3), bounds.height().max(1e-3));
    let origin = Vector2::new(bounds.x0, bounds.y0);
    let to_unit = |p: Vector2| Vector2::new((p.x - origin.x) / size.x, (p.y - origin.y) / size.y);
    let ellipse = |(center, radius): (Vector2, f32)| EllipseShape {
        center: to_unit(center),
        radius: Vector2::new(radius / size.x, radius / size.y),
    };

    PolygonGeometry {
        points: points.into_iter().map(to_unit).collect(),
        circumcircle: ellipse(circumcircle),
        incircle: ellipse(incircle),
        aspect: size,
    }
}

fn point_in_polygon(points: &[Vector2], p: Vector2) -> bool {
    let mut inside = false;
    let n = points.len();
    let mut j = n - 1;
    for i in 0..n {
        let (a, b) = (points[i], points[j]);
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            inside = !inside;
        }
        j = i;
    }
    inside
}

// ---------------------------------------------------------------- object

#[derive(Clone)]
pub struct PolygonObject {
    id: u64,
    spec: PolygonSpec,
    style: ObjectStyle,
    /// Where the unit square sits on the board (and how it is rotated).
    frame: Frame,
    geometry: Rc<PolygonGeometry>,
}

impl PolygonObject {
    pub fn new(spec: PolygonSpec, style: ObjectStyle, frame: Frame) -> Self {
        let spec = spec.normalized();
        let geometry = Rc::new(generate(&spec));
        PolygonObject { id: 0, spec, style, frame, geometry }
    }

    pub fn with_rotation(mut self, rotation: f32) -> Self {
        self.frame.rotation = rotation;
        self
    }

    /// Creates a polygon centred on `center` whose longer side is `max_side` long.
    pub fn placed(spec: PolygonSpec, style: ObjectStyle, center: Vector2, max_side: f32) -> Self {
        let spec = spec.normalized();
        let geometry = generate(&spec);
        let scale = max_side / geometry.aspect.x.max(geometry.aspect.y);
        let size = geometry.aspect * scale;
        PolygonObject { id: 0, spec, style, frame: Frame::centered(center, size), geometry: Rc::new(geometry) }
    }

    pub fn spec(&self) -> &PolygonSpec {
        &self.spec
    }

    fn to_world(&self, unit: Vector2) -> Vector2 {
        let b = self.frame.bbox;
        Vector2::new(b.x0 + unit.x * b.width(), b.y0 + unit.y * b.height())
    }

    fn world_points(&self) -> Vec<Vector2> {
        self.geometry.points.iter().map(|p| self.to_world(*p)).collect()
    }

    fn world_ellipse(&self, e: EllipseShape) -> (Vector2, f32, f32) {
        (
            self.to_world(e.center),
            e.radius.x * self.frame.bbox.width(),
            e.radius.y * self.frame.bbox.height(),
        )
    }

    fn trace_polygon(ctx: &CanvasRenderingContext2d, points: &[Vector2]) {
        ctx.begin_path();
        for (i, p) in points.iter().enumerate() {
            if i == 0 {
                ctx.move_to(p.x as f64, p.y as f64);
            } else {
                ctx.line_to(p.x as f64, p.y as f64);
            }
        }
        ctx.close_path();
    }

    fn stroke_ellipse(&self, ctx: &CanvasRenderingContext2d, shape: EllipseShape) {
        let (c, rx, ry) = self.world_ellipse(shape);
        ctx.begin_path();
        let _ = ctx.ellipse(c.x as f64, c.y as f64, rx.abs() as f64, ry.abs() as f64, 0.0, 0.0, TAU as f64);
        ctx.stroke();
    }

    fn circles(&self) -> Vec<EllipseShape> {
        let mut list = Vec::new();
        if self.spec.circle.has_circumscribed() {
            list.push(self.geometry.circumcircle);
        }
        if self.spec.circle.has_inscribed() {
            list.push(self.geometry.incircle);
        }
        list
    }

    pub fn from_parts(parts: &[&str]) -> Option<ObjectRef> {
        // polygon|sides|regular|right|circle|seed|labels_on|labels|edges|color|width|opacity|fill|pattern|gap|ccolor|cdash|x0|y0|x1|y1
        if parts.len() < 21 {
            return None;
        }
        let flag = |i: usize| parts[i] == "1";
        let number = |i: usize| parts[i].parse::<f32>().ok();
        let sides = parts[1].parse::<usize>().ok()?.clamp(MIN_SIDES, MAX_SIDES);

        let labels: Vec<String> = parts[7].split(',').map(|l| l.to_string()).collect();
        let edges: Vec<EdgeStyle> = parts[8]
            .split(';')
            .filter_map(|edge| {
                let (color, dash) = edge.split_once('/')?;
                Some(EdgeStyle { color: Color::hex(color).ok()?, dash: DashStyle::from_id(dash) })
            })
            .collect();

        let spec = PolygonSpec {
            sides,
            regular: flag(2),
            right_angle: flag(3),
            circle: CircleMode::from_id(parts[4]),
            seed: parts[5].parse().ok()?,
            show_labels: flag(6),
            labels,
            edges,
            circle_color: Color::hex(parts[15]).ok()?,
            circle_dash: DashStyle::from_id(parts[16]),
        };
        let style = ObjectStyle {
            color: Color::hex(parts[9]).ok()?,
            width: number(10)?,
            opacity: number(11)?,
            fill: if parts[12] == "-" { None } else { Some(Color::hex(parts[12]).ok()?) },
            dash: spec.edges.first().map(|e| e.dash).unwrap_or(DashStyle::Solid),
            corner_radius: 0.0,
            fill_pattern: FillPattern::from_id(parts[13]),
            hatch_gap: number(14)?,
        };
        let bbox = BoundingBox::from_values(number(17)?, number(18)?, number(19)?, number(20)?);
        let rotation = parts.get(21).and_then(|r| r.parse::<f32>().ok()).unwrap_or(0.0);
        Some(Rc::new(PolygonObject::new(spec, style, Frame::new(bbox).with_rotation(rotation))))
    }
}

impl WorkspaceObject for PolygonObject {
    fn draw(&self, ctx: &CanvasRenderingContext2d) {
        let points = self.world_points();
        let n = points.len();
        let style = &self.style;

        ctx.save();
        self.frame.apply(ctx);
        ctx.set_global_alpha(style.opacity as f64);
        ctx.set_line_cap("round");
        ctx.set_line_join("round");

        if let Some(fill) = style.fill {
            Self::trace_polygon(ctx, &points);
            fill_current_path(ctx, fill, style.fill_pattern, style.hatch_gap, self.frame.bbox);
        }

        // Circles go under the sides.
        if self.spec.circle != CircleMode::None {
            let width = (style.width * 0.75).max(1.0);
            ctx.set_stroke_style_str(&self.spec.circle_color.to_hex_string());
            ctx.set_line_width(width as f64);
            set_dash(ctx, &self.spec.circle_dash.pattern(width));
            for circle in self.circles() {
                self.stroke_ellipse(ctx, circle);
            }
        }

        // Every side has its own colour and dash style.
        ctx.set_line_width(style.width as f64);
        for i in 0..n {
            let edge = self.spec.edges.get(i).copied().unwrap_or_default();
            ctx.set_stroke_style_str(&edge.color.to_hex_string());
            set_dash(ctx, &edge.dash.pattern(style.width));
            let (a, b) = (points[i], points[(i + 1) % n]);
            ctx.begin_path();
            ctx.move_to(a.x as f64, a.y as f64);
            ctx.line_to(b.x as f64, b.y as f64);
            ctx.stroke();
        }
        set_dash(ctx, &[]);

        if self.spec.show_labels {
            let centroid = points.iter().fold(Vector2::ZERO, |acc, p| acc + *p) / n as f32;
            ctx.set_font(&format!("italic 600 {LABEL_SIZE}px 'Times New Roman', serif"));
            ctx.set_text_align("center");
            ctx.set_text_baseline("middle");
            ctx.set_fill_style_str(&style.color.to_hex_string());
            for (i, p) in points.iter().enumerate() {
                let outward = (*p - centroid).normalized();
                let at = *p + outward * (LABEL_SIZE as f32 * 0.95 + style.width / 2.0);
                let _ = ctx.fill_text(&self.spec.vertex_label(i), at.x as f64, at.y as f64);
            }
        }
        ctx.restore();
    }

    fn bounds(&self) -> BoundingBox {
        let extra = if self.spec.show_labels { LABEL_SIZE as f32 * 2.2 } else { 0.0 };
        self.frame
            .aabb()
            .inflate(Vector2::new(self.style.width + extra * 2.0, self.style.width + extra * 2.0))
    }

    fn geometry_bounds(&self) -> BoundingBox {
        self.frame.aabb()
    }

    fn hit_test(&self, point: Vector2, tolerance: f32) -> bool {
        let reach = self.style.width / 2.0 + tolerance;
        let slack = Vector2::new(reach * 2.0, reach * 2.0);
        let point = self.frame.to_local(point);
        if !self.frame.bbox.inflate(slack).point_intersects(point) {
            return false;
        }
        let points = self.world_points();
        if self.style.fill.is_some() && point_in_polygon(&points, point) {
            return true;
        }
        let n = points.len();
        (0..n).any(|i| point.distance_to_segment(points[i], points[(i + 1) % n]) <= reach)
    }

    fn translated(&self, delta: Vector2) -> ObjectRef {
        Rc::new(PolygonObject { frame: self.frame.translated(delta), ..self.clone() })
    }

    fn rotated(&self, angle: f32, center: Vector2) -> ObjectRef {
        Rc::new(PolygonObject { frame: self.frame.rotated(angle, center), ..self.clone() })
    }

    fn resized(&self, from: BoundingBox, to: BoundingBox) -> ObjectRef {
        Rc::new(PolygonObject { frame: self.frame.resized(from, to), ..self.clone() })
    }

    fn style(&self) -> ObjectStyle {
        self.style
    }

    fn capabilities(&self) -> Capabilities {
        Capabilities { fill: true, dash: true, corners: false, edit: EditKind::Polygon }
    }

    fn with_style(&self, new: ObjectStyle) -> ObjectRef {
        // Recolouring / restyling from the inspector applies to every side.
        let mut spec = self.spec.clone();
        if new.color != self.style.color {
            for edge in &mut spec.edges {
                edge.color = new.color;
            }
        }
        if new.dash != self.style.dash {
            for edge in &mut spec.edges {
                edge.dash = new.dash;
            }
        }
        Rc::new(PolygonObject {
            spec,
            style: ObjectStyle {
                width: new.width.max(0.5),
                opacity: new.opacity.clamp(0.0, 1.0),
                corner_radius: 0.0,
                ..new
            },
            ..self.clone()
        })
    }

    fn editable(&self) -> Option<Editable> {
        Some(Editable { spec: EditableSpec::Polygon(self.spec.clone()), frame: self.frame, scale: 1.0 })
    }

    fn id(&self) -> u64 {
        self.id
    }

    fn with_id(&self, id: u64) -> ObjectRef {
        Rc::new(PolygonObject { id, ..self.clone() })
    }

    fn tag(&self) -> u8 {
        3
    }

    fn write_binary(&self, w: &mut Writer) {
        let s = &self.spec;
        w.u8(s.sides as u8);
        w.bool(s.regular);
        w.bool(s.right_angle);
        w.u8(s.circle.byte());
        w.u32(s.seed);
        w.bool(s.show_labels);
        w.u8(s.labels.len() as u8);
        for label in &s.labels {
            w.str(label);
        }
        w.u8(s.edges.len() as u8);
        for edge in &s.edges {
            w.color(edge.color);
            w.u8(edge.dash.byte());
        }
        w.color(s.circle_color);
        w.u8(s.circle_dash.byte());
        w.style(&self.style);
        w.frame(&self.frame);
    }
}

impl PolygonObject {
    pub fn read_binary(r: &mut Reader) -> Option<ObjectRef> {
        let sides = (r.u8()? as usize).clamp(MIN_SIDES, MAX_SIDES);
        let regular = r.bool()?;
        let right_angle = r.bool()?;
        let circle = CircleMode::from_byte(r.u8()?);
        let seed = r.u32()?;
        let show_labels = r.bool()?;
        let label_count = r.u8()? as usize;
        let mut labels = Vec::new();
        for _ in 0..label_count {
            labels.push(r.str()?);
        }
        let edge_count = r.u8()? as usize;
        let mut edges = Vec::new();
        for _ in 0..edge_count {
            edges.push(EdgeStyle { color: r.color()?, dash: DashStyle::from_byte(r.u8()?) });
        }
        let circle_color = r.color()?;
        let circle_dash = DashStyle::from_byte(r.u8()?);
        let style = r.style()?;
        let frame = r.frame()?;
        let spec = PolygonSpec { sides, regular, right_angle, circle, seed, show_labels, labels, edges, circle_color, circle_dash };
        Some(Rc::new(PolygonObject::new(spec, style, frame)))
    }
}
