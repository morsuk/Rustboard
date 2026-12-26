use web_sys::CanvasRenderingContext2d;

use crate::core::workspace::map_axis;
use crate::math::bounding_box::BoundingBox;
use crate::math::vector2::Vector2;

/// A box that can be rotated about its centre. Polygons, 3D shapes, graphs and
/// rectangle-like shapes are all "a drawing laid out in a frame".
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    /// The unrotated box.
    pub bbox: BoundingBox,
    /// Radians, clockwise on screen.
    pub rotation: f32,
}

impl Frame {
    pub fn new(bbox: BoundingBox) -> Frame {
        Frame { bbox, rotation: 0.0 }
    }

    pub fn with_rotation(mut self, rotation: f32) -> Frame {
        self.rotation = rotation;
        self
    }

    pub fn centered(center: Vector2, size: Vector2) -> Frame {
        Frame::new(BoundingBox::from_corner_and_size(center - size * 0.5f32, size))
    }

    pub fn center(&self) -> Vector2 {
        self.bbox.center()
    }

    pub fn is_rotated(&self) -> bool {
        self.rotation.abs() > 1e-5
    }

    pub fn corners(&self) -> [Vector2; 4] {
        let b = self.bbox;
        let c = self.center();
        [
            Vector2::new(b.x0, b.y0),
            Vector2::new(b.x1, b.y0),
            Vector2::new(b.x1, b.y1),
            Vector2::new(b.x0, b.y1),
        ]
        .map(|p| p.rotated_around(c, self.rotation))
    }

    /// Axis-aligned bounds of the rotated box.
    pub fn aabb(&self) -> BoundingBox {
        self.corners()
            .iter()
            .map(|p| BoundingBox::from_vectors(*p, *p))
            .reduce(|a, b| a.union(b))
            .unwrap_or(self.bbox)
    }

    /// Maps a board point into the frame's unrotated space.
    pub fn to_local(&self, p: Vector2) -> Vector2 {
        p.rotated_around(self.center(), -self.rotation)
    }

    pub fn translated(&self, delta: Vector2) -> Frame {
        Frame { bbox: self.bbox.translated(delta), rotation: self.rotation }
    }

    pub fn rotated(&self, angle: f32, about: Vector2) -> Frame {
        let center = self.center().rotated_around(about, angle);
        let size = Vector2::new(self.bbox.width(), self.bbox.height());
        Frame::centered(center, size).with_rotation(self.rotation + angle)
    }

    /// Follows a resize of the selection box `from` -> `to`.
    pub fn resized(&self, from: BoundingBox, to: BoundingBox) -> Frame {
        let c = self.center();
        let center = Vector2::new(
            map_axis(c.x, from.x0, from.x1, to.x0, to.x1),
            map_axis(c.y, from.y0, from.y1, to.y0, to.y1),
        );
        let sx = if from.width() > 1e-4 { to.width() / from.width() } else { 1.0 };
        let sy = if from.height() > 1e-4 { to.height() / from.height() } else { 1.0 };
        let (s, co) = self.rotation.sin_cos();
        // Exact for 0° and 90°, smooth in between.
        let w = (self.bbox.width() * (co * sx).hypot(s * sy)).max(1.0);
        let h = (self.bbox.height() * (s * sx).hypot(co * sy)).max(1.0);
        Frame::centered(center, Vector2::new(w, h)).with_rotation(self.rotation)
    }

    /// Applies the frame's rotation to `ctx` (call `save()` first, `restore()` after).
    pub fn apply(&self, ctx: &CanvasRenderingContext2d) {
        if self.is_rotated() {
            let c = self.center();
            let _ = ctx.translate(c.x as f64, c.y as f64);
            let _ = ctx.rotate(self.rotation as f64);
            let _ = ctx.translate(-c.x as f64, -c.y as f64);
        }
    }
}
