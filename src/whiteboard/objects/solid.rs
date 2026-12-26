//! 3D shape generator: wireframe solids drawn in orthographic projection.
//! Edges hidden behind the solid are drawn dashed and less opaque.
//!
//! Like polygons, a solid is stored as a recipe ([`SolidSpec`]) laid out in a rotatable frame.
//! Everything is turned into polylines in the unit square, so curved solids (cylinder, cone,
//! sphere) are just sampled curves that stretch with the frame.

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
use crate::whiteboard::objects::polygon::{auto_label, sanitize_label};

pub const MIN_SIDES: usize = 3;
pub const MAX_SIDES: usize = 12;
pub const MAX_LABELS: usize = 26;
const CURVE_SAMPLES: usize = 96;
const LABEL_SIZE: f64 = 16.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SolidKind {
    Cube,
    Cuboid,
    Prism,
    Pyramid,
    Cylinder,
    Cone,
    Sphere,
    Tetrahedron,
    Octahedron,
}

impl SolidKind {
    pub const ALL: [SolidKind; 9] = [
        SolidKind::Cube,
        SolidKind::Cuboid,
        SolidKind::Prism,
        SolidKind::Pyramid,
        SolidKind::Cylinder,
        SolidKind::Cone,
        SolidKind::Sphere,
        SolidKind::Tetrahedron,
        SolidKind::Octahedron,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SolidKind::Cube => "Cube",
            SolidKind::Cuboid => "Cuboid",
            SolidKind::Prism => "Prism",
            SolidKind::Pyramid => "Pyramid",
            SolidKind::Cylinder => "Cylinder",
            SolidKind::Cone => "Cone",
            SolidKind::Sphere => "Sphere",
            SolidKind::Tetrahedron => "Tetrahedron",
            SolidKind::Octahedron => "Octahedron",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            SolidKind::Cube => "cube",
            SolidKind::Cuboid => "cuboid",
            SolidKind::Prism => "prism",
            SolidKind::Pyramid => "pyramid",
            SolidKind::Cylinder => "cylinder",
            SolidKind::Cone => "cone",
            SolidKind::Sphere => "sphere",
            SolidKind::Tetrahedron => "tetra",
            SolidKind::Octahedron => "octa",
        }
    }

    pub fn byte(self) -> u8 {
        Self::ALL.iter().position(|k| *k == self).unwrap_or(0) as u8
    }

    pub fn from_byte(byte: u8) -> SolidKind {
        Self::ALL.get(byte as usize).copied().unwrap_or(SolidKind::Cube)
    }

    pub fn from_id(id: &str) -> SolidKind {
        match id {
            "cuboid" => SolidKind::Cuboid,
            "prism" => SolidKind::Prism,
            "pyramid" => SolidKind::Pyramid,
            "cylinder" => SolidKind::Cylinder,
            "cone" => SolidKind::Cone,
            "sphere" => SolidKind::Sphere,
            "tetra" => SolidKind::Tetrahedron,
            "octa" => SolidKind::Octahedron,
            _ => SolidKind::Cube,
        }
    }

    pub fn uses_sides(self) -> bool {
        matches!(self, SolidKind::Prism | SolidKind::Pyramid)
    }

    pub fn uses_height(self) -> bool {
        matches!(self, SolidKind::Prism | SolidKind::Pyramid | SolidKind::Cylinder | SolidKind::Cone)
    }

    pub fn uses_box_size(self) -> bool {
        self == SolidKind::Cuboid
    }

    /// Has a meaningful height line (apex / top centre to base centre).
    pub fn has_height_line(self) -> bool {
        matches!(self, SolidKind::Pyramid | SolidKind::Cone | SolidKind::Prism | SolidKind::Cylinder)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SolidSpec {
    pub kind: SolidKind,
    /// Base sides for prisms and pyramids.
    pub sides: usize,
    /// Cuboid dimensions.
    pub width: f32,
    pub depth: f32,
    /// Height for prisms, pyramids, cylinders, cones and cuboids (relative to a base radius of 1).
    pub height: f32,
    /// Horizontal view angle in degrees.
    pub yaw: f32,
    /// Vertical view angle in degrees (positive = looking down on it).
    pub pitch: f32,
    pub show_hidden: bool,
    /// 0.1 ..= 0.9
    pub hidden_opacity: f32,
    pub hidden_dash: DashStyle,
    pub show_height: bool,
    pub show_labels: bool,
    /// Custom labels for the labelled points; empty = automatic letters.
    pub labels: Vec<String>,
}

impl Default for SolidSpec {
    fn default() -> Self {
        SolidSpec {
            kind: SolidKind::Cube,
            sides: 5,
            width: 1.6,
            depth: 1.0,
            height: 1.0,
            yaw: -30.0,
            pitch: 25.0,
            show_hidden: true,
            hidden_opacity: 0.45,
            hidden_dash: DashStyle::Dashed,
            show_height: false,
            show_labels: true,
            labels: vec![String::new(); MAX_LABELS],
        }
    }
}

impl SolidSpec {
    /// How many points get a label for this kind.
    pub fn label_count(&self) -> usize {
        let count = match self.kind {
            SolidKind::Cube | SolidKind::Cuboid => 8,
            SolidKind::Prism => self.sides * 2,
            SolidKind::Pyramid => self.sides + 1,
            SolidKind::Cylinder => 2,
            SolidKind::Cone => 2,
            SolidKind::Sphere => 1,
            SolidKind::Tetrahedron => 4,
            SolidKind::Octahedron => 6,
        };
        count.min(MAX_LABELS)
    }

    pub fn label(&self, index: usize) -> String {
        match self.labels.get(index) {
            Some(custom) if !custom.trim().is_empty() => custom.trim().to_string(),
            _ => auto_label(index),
        }
    }

    fn normalized(mut self) -> SolidSpec {
        self.sides = self.sides.clamp(MIN_SIDES, MAX_SIDES);
        self.labels.resize(MAX_LABELS, String::new());
        self.hidden_opacity = self.hidden_opacity.clamp(0.05, 1.0);
        self
    }
}

// ---------------------------------------------------------------- 3D helpers

type V3 = [f32; 3];

struct View {
    sin_yaw: f32,
    cos_yaw: f32,
    sin_pitch: f32,
    cos_pitch: f32,
}

impl View {
    fn new(yaw_deg: f32, pitch_deg: f32) -> View {
        let (sin_yaw, cos_yaw) = yaw_deg.to_radians().sin_cos();
        let (sin_pitch, cos_pitch) = pitch_deg.to_radians().sin_cos();
        View { sin_yaw, cos_yaw, sin_pitch, cos_pitch }
    }

    /// Rotated coordinates (x right, y up, z towards the viewer).
    fn rotate(&self, v: V3) -> V3 {
        let x1 = v[0] * self.cos_yaw + v[2] * self.sin_yaw;
        let z1 = -v[0] * self.sin_yaw + v[2] * self.cos_yaw;
        let y2 = v[1] * self.cos_pitch - z1 * self.sin_pitch;
        let z2 = v[1] * self.sin_pitch + z1 * self.cos_pitch;
        [x1, y2, z2]
    }

    /// Depth after only the yaw turn: > 0 means "on the near side" of a vertical axis.
    fn yaw_depth(&self, v: V3) -> f32 {
        -v[0] * self.sin_yaw + v[2] * self.cos_yaw
    }

    fn project(&self, v: V3) -> Vector2 {
        let r = self.rotate(v);
        Vector2::new(r[0], -r[1])
    }
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

struct Polyhedron {
    vertices: Vec<V3>,
    faces: Vec<Vec<usize>>,
}

fn ring(n: usize, y: f32) -> Vec<V3> {
    (0..n)
        .map(|i| {
            let a = TAU * i as f32 / n as f32 + PI / 2.0;
            [a.cos(), y, a.sin()]
        })
        .collect()
}

fn polyhedron(spec: &SolidSpec) -> Option<Polyhedron> {
    let h = spec.height.clamp(0.2, 4.0);
    Some(match spec.kind {
        SolidKind::Cube | SolidKind::Cuboid => {
            let (w, hh, d) = if spec.kind == SolidKind::Cube {
                (1.0, 1.0, 1.0)
            } else {
                (spec.width, h, spec.depth)
            };
            let mut vertices = Vec::new();
            for &y in &[-1.0f32, 1.0] {
                for &(x, z) in &[(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                    vertices.push([x * w, y * hh, z * d]);
                }
            }
            // 0..4 bottom, 4..8 top
            let faces = vec![
                vec![0, 1, 2, 3],
                vec![4, 5, 6, 7],
                vec![0, 1, 5, 4],
                vec![1, 2, 6, 5],
                vec![2, 3, 7, 6],
                vec![3, 0, 4, 7],
            ];
            Polyhedron { vertices, faces }
        }
        SolidKind::Prism => {
            let n = spec.sides;
            let mut vertices = ring(n, -h);
            vertices.extend(ring(n, h));
            let mut faces = vec![(0..n).collect::<Vec<_>>(), (n..2 * n).collect::<Vec<_>>()];
            for i in 0..n {
                let j = (i + 1) % n;
                faces.push(vec![i, j, n + j, n + i]);
            }
            Polyhedron { vertices, faces }
        }
        SolidKind::Pyramid => {
            let n = spec.sides;
            let mut vertices = ring(n, -h);
            vertices.push([0.0, h, 0.0]);
            let mut faces = vec![(0..n).collect::<Vec<_>>()];
            for i in 0..n {
                faces.push(vec![i, (i + 1) % n, n]);
            }
            Polyhedron { vertices, faces }
        }
        SolidKind::Tetrahedron => {
            let vertices = vec![[1.0, 1.0, 1.0], [1.0, -1.0, -1.0], [-1.0, 1.0, -1.0], [-1.0, -1.0, 1.0]];
            let faces = vec![vec![0, 1, 2], vec![0, 1, 3], vec![0, 2, 3], vec![1, 2, 3]];
            Polyhedron { vertices, faces }
        }
        SolidKind::Octahedron => {
            let vertices = vec![
                [1.3, 0.0, 0.0],
                [-1.3, 0.0, 0.0],
                [0.0, 1.3, 0.0],
                [0.0, -1.3, 0.0],
                [0.0, 0.0, 1.3],
                [0.0, 0.0, -1.3],
            ];
            let mut faces = Vec::new();
            for &x in &[0usize, 1] {
                for &y in &[2usize, 3] {
                    for &z in &[4usize, 5] {
                        faces.push(vec![x, y, z]);
                    }
                }
            }
            Polyhedron { vertices, faces }
        }
        _ => return None,
    })
}

/// Convex hull (Andrew's monotone chain); returns indices into `points`.
fn convex_hull(points: &[Vector2]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..points.len()).collect();
    order.sort_by(|a, b| {
        points[*a]
            .x
            .partial_cmp(&points[*b].x)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(points[*a].y.partial_cmp(&points[*b].y).unwrap_or(std::cmp::Ordering::Equal))
    });
    let cross2 = |o: Vector2, a: Vector2, b: Vector2| (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x);
    let mut hull: Vec<usize> = Vec::new();
    for pass in 0..2 {
        let start = hull.len();
        let iter: Box<dyn Iterator<Item = &usize>> = if pass == 0 { Box::new(order.iter()) } else { Box::new(order.iter().rev()) };
        for &i in iter {
            while hull.len() >= start + 2
                && cross2(points[hull[hull.len() - 2]], points[hull[hull.len() - 1]], points[i]) <= 0.0
            {
                hull.pop();
            }
            hull.push(i);
        }
        hull.pop();
    }
    hull
}

// ---------------------------------------------------------------- geometry

#[derive(Clone, Debug, Default)]
pub struct SolidGeometry {
    /// Edges that are visible (drawn solid).
    pub visible: Vec<Vec<Vector2>>,
    /// Edges hidden behind the solid (dashed, translucent).
    pub hidden: Vec<Vec<Vector2>>,
    /// Height lines and similar helpers (dashed).
    pub helpers: Vec<Vec<Vector2>>,
    /// Polygons to fill (the visible faces / the silhouette).
    pub fills: Vec<Vec<Vector2>>,
    /// Labelled points with the direction labels should be pushed away in.
    pub label_points: Vec<(Vector2, Vector2)>,
    /// Width / height of the projected figure in generation units.
    pub aspect: Vector2,
}

struct Builder {
    visible: Vec<Vec<Vector2>>,
    hidden: Vec<Vec<Vector2>>,
    helpers: Vec<Vec<Vector2>>,
    fills: Vec<Vec<Vector2>>,
    labels: Vec<(Vector2, Vector2)>,
}

/// Splits a sampled closed curve into runs of visible / hidden points.
fn split_runs(samples: &[(Vector2, bool)], closed: bool) -> Vec<(bool, Vec<Vector2>)> {
    let mut runs: Vec<(bool, Vec<Vector2>)> = Vec::new();
    let n = samples.len();
    let count = if closed { n } else { n.saturating_sub(1) };
    for i in 0..count {
        let (a, va) = samples[i];
        let (b, vb) = samples[(i + 1) % n];
        let segment_visible = va && vb;
        match runs.last_mut() {
            Some((flag, points)) if *flag == segment_visible => points.push(b),
            _ => runs.push((segment_visible, vec![a, b])),
        }
    }
    runs
}

pub fn generate(spec: &SolidSpec) -> SolidGeometry {
    let view = View::new(spec.yaw, spec.pitch);
    let h = spec.height.clamp(0.2, 4.0);
    let mut b = Builder { visible: vec![], hidden: vec![], helpers: vec![], fills: vec![], labels: vec![] };
    let camera_above = view.sin_pitch > 1e-4;
    let camera_below = view.sin_pitch < -1e-4;

    if let Some(poly) = polyhedron(spec) {
        let rotated: Vec<V3> = poly.vertices.iter().map(|v| view.rotate(*v)).collect();
        let screen: Vec<Vector2> = rotated.iter().map(|r| Vector2::new(r[0], -r[1])).collect();

        // Front-facing test per face (solids are centred on the origin, so the outward side
        // is the one pointing away from the origin).
        let front: Vec<bool> = poly
            .faces
            .iter()
            .map(|face| {
                let (p0, p1, p2) = (rotated[face[0]], rotated[face[1]], rotated[face[2]]);
                let mut normal = cross(sub(p1, p0), sub(p2, p0));
                let center = face.iter().fold([0.0f32; 3], |acc, i| {
                    [acc[0] + rotated[*i][0], acc[1] + rotated[*i][1], acc[2] + rotated[*i][2]]
                });
                if dot(normal, center) < 0.0 {
                    normal = [-normal[0], -normal[1], -normal[2]];
                }
                normal[2] > 1e-4
            })
            .collect();

        // Edge -> adjacent faces
        let mut edges: Vec<((usize, usize), Vec<usize>)> = Vec::new();
        for (fi, face) in poly.faces.iter().enumerate() {
            for k in 0..face.len() {
                let (a, c) = (face[k], face[(k + 1) % face.len()]);
                let key = (a.min(c), a.max(c));
                match edges.iter_mut().find(|(e, _)| *e == key) {
                    Some((_, list)) => list.push(fi),
                    None => edges.push((key, vec![fi])),
                }
            }
        }
        for ((a, c), faces) in &edges {
            let line = vec![screen[*a], screen[*c]];
            if faces.iter().any(|f| front[*f]) {
                b.visible.push(line);
            } else {
                b.hidden.push(line);
            }
        }
        for (fi, face) in poly.faces.iter().enumerate() {
            if front[fi] {
                b.fills.push(face.iter().map(|i| screen[*i]).collect());
            }
        }

        let centroid = screen.iter().fold(Vector2::ZERO, |acc, p| acc + *p) / screen.len() as f32;
        for p in &screen {
            b.labels.push((*p, (*p - centroid).normalized()));
        }

        if spec.show_height && spec.kind.has_height_line() {
            let (top, bottom) = match spec.kind {
                SolidKind::Pyramid => (poly.vertices[spec.sides], [0.0, -h, 0.0]),
                _ => ([0.0, h, 0.0], [0.0, -h, 0.0]),
            };
            b.helpers.push(vec![view.project(top), view.project(bottom)]);
        }
    } else {
        match spec.kind {
            SolidKind::Sphere => {
                let outline: Vec<Vector2> = (0..CURVE_SAMPLES)
                    .map(|i| {
                        let a = TAU * i as f32 / CURVE_SAMPLES as f32;
                        Vector2::new(a.cos(), a.sin())
                    })
                    .collect();
                b.visible.push({
                    let mut closed = outline.clone();
                    closed.push(outline[0]);
                    closed
                });
                b.fills.push(outline);

                // Equator and one meridian: the near half is visible.
                for plane in 0..2 {
                    let samples: Vec<(Vector2, bool)> = (0..CURVE_SAMPLES)
                        .map(|i| {
                            let a = TAU * i as f32 / CURVE_SAMPLES as f32;
                            let v = if plane == 0 { [a.cos(), 0.0, a.sin()] } else { [a.cos(), a.sin(), 0.0] };
                            (view.project(v), view.rotate(v)[2] > 0.0)
                        })
                        .collect();
                    for (visible, points) in split_runs(&samples, true) {
                        if visible {
                            b.visible.push(points);
                        } else {
                            b.hidden.push(points);
                        }
                    }
                }
                b.labels.push((Vector2::ZERO, Vector2::new(0.0, 1.0)));
            }
            SolidKind::Cylinder | SolidKind::Cone => {
                let is_cone = spec.kind == SolidKind::Cone;
                let rim = |y: f32| -> Vec<(Vector2, bool)> {
                    (0..CURVE_SAMPLES)
                        .map(|i| {
                            let a = TAU * i as f32 / CURVE_SAMPLES as f32;
                            let v = [a.cos(), y, a.sin()];
                            (view.project(v), view.yaw_depth(v) > 0.0)
                        })
                        .collect()
                };
                let bottom = rim(-h);
                let top = if is_cone { Vec::new() } else { rim(h) };

                // Rim visibility: the near half always; the far half only if that cap faces us.
                let mut emit_rim = |samples: &[(Vector2, bool)], cap_faces_camera: bool| {
                    let adjusted: Vec<(Vector2, bool)> = samples.iter().map(|(p, near)| (*p, *near || cap_faces_camera)).collect();
                    for (visible, points) in split_runs(&adjusted, true) {
                        if visible {
                            b.visible.push(points);
                        } else {
                            b.hidden.push(points);
                        }
                    }
                };
                emit_rim(&bottom, camera_below);
                if !is_cone {
                    emit_rim(&top, camera_above);
                }

                // Silhouette = hull edges joining different parts of the solid.
                let apex = view.project([0.0, h, 0.0]);
                let mut points: Vec<Vector2> = bottom.iter().map(|(p, _)| *p).collect();
                let mut group: Vec<u8> = vec![2; points.len()];
                if is_cone {
                    points.push(apex);
                    group.push(0);
                } else {
                    points.extend(top.iter().map(|(p, _)| *p));
                    group.extend(std::iter::repeat(1).take(top.len()));
                }
                let hull = convex_hull(&points);
                for k in 0..hull.len() {
                    let (i, j) = (hull[k], hull[(k + 1) % hull.len()]);
                    if group[i] != group[j] {
                        b.visible.push(vec![points[i], points[j]]);
                    }
                }
                b.fills.push(hull.iter().map(|i| points[*i]).collect());

                let top_center = view.project([0.0, h, 0.0]);
                let bottom_center = view.project([0.0, -h, 0.0]);
                if spec.show_height {
                    b.helpers.push(vec![top_center, bottom_center]);
                }
                // Labelled points: cone = apex + base centre, cylinder = the two cap centres.
                if is_cone {
                    b.labels.push((top_center, Vector2::new(0.0, -1.0)));
                    b.labels.push((bottom_center, Vector2::new(0.0, 1.0)));
                } else {
                    b.labels.push((bottom_center, Vector2::new(0.0, 1.0)));
                    b.labels.push((top_center, Vector2::new(0.0, -1.0)));
                }
            }
            _ => {}
        }
    }

    // Normalise everything to the unit square.
    let mut bounds: Option<BoundingBox> = None;
    for line in b.visible.iter().chain(&b.hidden).chain(&b.helpers) {
        for p in line {
            let bb = BoundingBox::from_vectors(*p, *p);
            bounds = Some(bounds.map_or(bb, |acc| acc.union(bb)));
        }
    }
    let bounds = bounds.unwrap_or(BoundingBox::from_values(-1.0, -1.0, 1.0, 1.0));
    let size = Vector2::new(bounds.width().max(1e-3), bounds.height().max(1e-3));
    let origin = Vector2::new(bounds.x0, bounds.y0);
    let unit = |p: Vector2| Vector2::new((p.x - origin.x) / size.x, (p.y - origin.y) / size.y);
    let unit_line = |line: &Vec<Vector2>| -> Vec<Vector2> { line.iter().map(|p| unit(*p)).collect() };

    SolidGeometry {
        visible: b.visible.iter().map(unit_line).collect(),
        hidden: b.hidden.iter().map(unit_line).collect(),
        helpers: b.helpers.iter().map(unit_line).collect(),
        fills: b.fills.iter().map(unit_line).collect(),
        label_points: b.labels.iter().map(|(p, d)| (unit(*p), *d)).collect(),
        aspect: size,
    }
}

// ---------------------------------------------------------------- object

#[derive(Clone)]
pub struct SolidObject {
    id: u64,
    spec: SolidSpec,
    style: ObjectStyle,
    frame: Frame,
    geometry: Rc<SolidGeometry>,
}

impl SolidObject {
    pub fn new(spec: SolidSpec, style: ObjectStyle, frame: Frame) -> Self {
        let spec = spec.normalized();
        let geometry = Rc::new(generate(&spec));
        SolidObject { id: 0, spec, style, frame, geometry }
    }

    pub fn placed(spec: SolidSpec, style: ObjectStyle, center: Vector2, max_side: f32) -> Self {
        let spec = spec.normalized();
        let geometry = generate(&spec);
        let scale = max_side / geometry.aspect.x.max(geometry.aspect.y);
        let size = geometry.aspect * scale;
        SolidObject {
            id: 0,
            spec,
            style,
            frame: Frame::centered(center, size),
            geometry: Rc::new(geometry),
        }
    }

    pub fn with_rotation(mut self, rotation: f32) -> Self {
        self.frame.rotation = rotation;
        self
    }

    fn to_world(&self, unit: Vector2) -> Vector2 {
        let b = self.frame.bbox;
        Vector2::new(b.x0 + unit.x * b.width(), b.y0 + unit.y * b.height())
    }

    fn stroke_lines(&self, ctx: &CanvasRenderingContext2d, lines: &[Vec<Vector2>]) {
        ctx.begin_path();
        for line in lines {
            for (i, p) in line.iter().enumerate() {
                let w = self.to_world(*p);
                if i == 0 {
                    ctx.move_to(w.x as f64, w.y as f64);
                } else {
                    ctx.line_to(w.x as f64, w.y as f64);
                }
            }
        }
        ctx.stroke();
    }

    pub fn from_parts(parts: &[&str]) -> Option<ObjectRef> {
        // solid|kind|sides|width|height|depth|yaw|pitch|hidden|h_opacity|h_dash|height_line|labels_on|labels|color|lw|opacity|fill|pattern|gap|x0|y0|x1|y1|rotation
        if parts.len() < 25 {
            return None;
        }
        let flag = |i: usize| parts[i] == "1";
        let number = |i: usize| parts[i].parse::<f32>().ok();
        let spec = SolidSpec {
            kind: SolidKind::from_id(parts[1]),
            sides: parts[2].parse().ok()?,
            width: number(3)?,
            height: number(4)?,
            depth: number(5)?,
            yaw: number(6)?,
            pitch: number(7)?,
            show_hidden: flag(8),
            hidden_opacity: number(9)?,
            hidden_dash: DashStyle::from_id(parts[10]),
            show_height: flag(11),
            show_labels: flag(12),
            labels: parts[13].split(',').map(|l| l.to_string()).collect(),
        };
        let style = ObjectStyle {
            color: Color::hex(parts[14]).ok()?,
            width: number(15)?,
            opacity: number(16)?,
            fill: if parts[17] == "-" { None } else { Some(Color::hex(parts[17]).ok()?) },
            fill_pattern: FillPattern::from_id(parts[18]),
            hatch_gap: number(19)?,
            ..ObjectStyle::default()
        };
        let frame = Frame::new(BoundingBox::from_values(number(20)?, number(21)?, number(22)?, number(23)?))
            .with_rotation(number(24)?);
        Some(Rc::new(SolidObject::new(spec, style, frame)))
    }
}

impl WorkspaceObject for SolidObject {
    fn draw(&self, ctx: &CanvasRenderingContext2d) {
        let style = &self.style;
        let g = &self.geometry;
        let color = style.color.to_hex_string();

        ctx.save();
        self.frame.apply(ctx);
        ctx.set_line_cap("round");
        ctx.set_line_join("round");

        // Faces
        if let Some(fill) = style.fill {
            ctx.set_global_alpha(style.opacity as f64);
            for face in &g.fills {
                ctx.begin_path();
                for (i, p) in face.iter().enumerate() {
                    let w = self.to_world(*p);
                    if i == 0 {
                        ctx.move_to(w.x as f64, w.y as f64);
                    } else {
                        ctx.line_to(w.x as f64, w.y as f64);
                    }
                }
                ctx.close_path();
                fill_current_path(ctx, fill, style.fill_pattern, style.hatch_gap, self.frame.bbox);
            }
        }

        ctx.set_stroke_style_str(&color);
        ctx.set_line_width(style.width as f64);

        // Hidden edges: dashed and less opaque.
        if self.spec.show_hidden && !g.hidden.is_empty() {
            ctx.set_global_alpha((style.opacity * self.spec.hidden_opacity) as f64);
            set_dash(ctx, &self.spec.hidden_dash.pattern(style.width));
            self.stroke_lines(ctx, &g.hidden);
        }
        if !g.helpers.is_empty() {
            ctx.set_global_alpha((style.opacity * 0.8) as f64);
            set_dash(ctx, &DashStyle::Dashed.pattern(style.width));
            self.stroke_lines(ctx, &g.helpers);
        }

        // Visible edges
        ctx.set_global_alpha(style.opacity as f64);
        set_dash(ctx, &[]);
        self.stroke_lines(ctx, &g.visible);

        // Labels
        if self.spec.show_labels {
            ctx.set_font(&format!("italic 600 {LABEL_SIZE}px 'Times New Roman', serif"));
            ctx.set_text_align("center");
            ctx.set_text_baseline("middle");
            ctx.set_fill_style_str(&color);
            let count = self.spec.label_count();
            for (i, (p, direction)) in g.label_points.iter().enumerate().take(count) {
                let w = self.to_world(*p);
                let at = w + *direction * (LABEL_SIZE as f32 * 0.95 + style.width / 2.0);
                let _ = ctx.fill_text(&self.spec.label(i), at.x as f64, at.y as f64);
                if matches!(self.spec.kind, SolidKind::Sphere | SolidKind::Cone | SolidKind::Cylinder)
                    && !(self.spec.kind == SolidKind::Cone && i == 0)
                {
                    ctx.begin_path();
                    let _ = ctx.arc(w.x as f64, w.y as f64, 2.6, 0.0, std::f64::consts::TAU);
                    ctx.fill();
                }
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
        let local = self.frame.to_local(point);
        let reach = self.style.width / 2.0 + tolerance;
        let grow = Vector2::new(reach * 2.0, reach * 2.0);
        if !self.frame.bbox.inflate(grow).point_intersects(local) {
            return false;
        }
        let near_line = |line: &Vec<Vector2>| {
            line.windows(2).any(|s| {
                local.distance_to_segment(self.to_world(s[0]), self.to_world(s[1])) <= reach
            })
        };
        let lines = self.geometry.visible.iter().chain(&self.geometry.hidden);
        if lines.clone().any(near_line) {
            return true;
        }
        // Clicking the (filled) body also selects it.
        self.style.fill.is_some()
    }

    fn translated(&self, delta: Vector2) -> ObjectRef {
        Rc::new(SolidObject { frame: self.frame.translated(delta), ..self.clone() })
    }

    fn rotated(&self, angle: f32, center: Vector2) -> ObjectRef {
        Rc::new(SolidObject { frame: self.frame.rotated(angle, center), ..self.clone() })
    }

    fn resized(&self, from: BoundingBox, to: BoundingBox) -> ObjectRef {
        Rc::new(SolidObject { frame: self.frame.resized(from, to), ..self.clone() })
    }

    fn style(&self) -> ObjectStyle {
        self.style
    }

    fn capabilities(&self) -> Capabilities {
        Capabilities { fill: true, dash: false, corners: false, edit: EditKind::Solid }
    }

    fn with_style(&self, new: ObjectStyle) -> ObjectRef {
        Rc::new(SolidObject {
            style: ObjectStyle {
                width: new.width.max(0.5),
                opacity: new.opacity.clamp(0.0, 1.0),
                ..new
            },
            ..self.clone()
        })
    }

    fn editable(&self) -> Option<Editable> {
        Some(Editable { spec: EditableSpec::Solid(self.spec.clone()), frame: self.frame, scale: 1.0 })
    }

    fn id(&self) -> u64 {
        self.id
    }

    fn with_id(&self, id: u64) -> ObjectRef {
        Rc::new(SolidObject { id, ..self.clone() })
    }

    fn tag(&self) -> u8 {
        4
    }

    fn write_binary(&self, w: &mut Writer) {
        let s = &self.spec;
        w.u8(s.kind.byte());
        w.u8(s.sides as u8);
        w.f32(s.width);
        w.f32(s.depth);
        w.f32(s.height);
        w.f32(s.yaw);
        w.f32(s.pitch);
        w.bool(s.show_hidden);
        w.f32(s.hidden_opacity);
        w.u8(s.hidden_dash.byte());
        w.bool(s.show_height);
        w.bool(s.show_labels);
        w.u8(s.labels.len() as u8);
        for label in &s.labels {
            w.str(label);
        }
        w.style(&self.style);
        w.frame(&self.frame);
    }
}

impl SolidObject {
    pub fn read_binary(r: &mut Reader) -> Option<ObjectRef> {
        let kind = SolidKind::from_byte(r.u8()?);
        let sides = r.u8()? as usize;
        let width = r.f32()?;
        let depth = r.f32()?;
        let height = r.f32()?;
        let yaw = r.f32()?;
        let pitch = r.f32()?;
        let show_hidden = r.bool()?;
        let hidden_opacity = r.f32()?;
        let hidden_dash = DashStyle::from_byte(r.u8()?);
        let show_height = r.bool()?;
        let show_labels = r.bool()?;
        let label_count = r.u8()? as usize;
        let mut labels = Vec::new();
        for _ in 0..label_count {
            labels.push(r.str()?);
        }
        let style = r.style()?;
        let frame = r.frame()?;
        let spec = SolidSpec {
            kind, sides, width, depth, height, yaw, pitch, show_hidden, hidden_opacity, hidden_dash, show_height, show_labels, labels,
        };
        Some(Rc::new(SolidObject::new(spec, style, frame)))
    }
}
