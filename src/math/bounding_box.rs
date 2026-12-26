use crate::math::vector2::Vector2;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoundingBox {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

impl BoundingBox {
    pub fn from_values(x0: f32, y0: f32, x1: f32, y1: f32) -> BoundingBox {
        BoundingBox { x0: x0.min(x1), y0: y0.min(y1), x1: x0.max(x1), y1: y0.max(y1) }
    }

    pub fn from_vectors(a: Vector2, b: Vector2) -> BoundingBox {
        Self::from_values(a.x, a.y, b.x, b.y)
    }

    pub fn from_corner_and_size(position: Vector2, size: Vector2) -> BoundingBox {
        BoundingBox {
            x0: position.x,
            y0: position.y,
            x1: position.x + size.x,
            y1: position.y + size.y,
        }
    }

    #[inline]
    pub fn intersects(&self, other: BoundingBox) -> bool {
        self.x1 >= other.x0 && self.x0 <= other.x1 && self.y1 >= other.y0 && self.y0 <= other.y1
    }

    #[inline]
    pub fn overlaps(&self, other: BoundingBox) -> bool {
        self.x1 > other.x0 && self.x0 < other.x1 && self.y1 > other.y0 && self.y0 < other.y1
    }

    #[inline]
    pub fn penetration(&self, other: BoundingBox) -> Vector2 {
        if !self.overlaps(other) {
            return Vector2::ZERO;
        }
        let overlap_x: f32 = self.x1.min(other.x1) - self.x0.max(other.x0);
        let overlap_y: f32 = self.y1.min(other.y1) - self.y0.max(other.y0);

        let self_cx: f32 = (self.x0 + self.x1) * 0.5;
        let other_cx: f32 = (other.x0 + other.x1) * 0.5;
        let self_cy: f32 = (self.y0 + self.y1) * 0.5;
        let other_cy: f32 = (other.y0 + other.y1) * 0.5;

        if overlap_x < overlap_y {
            let sign: f32 = if self_cx < other_cx { -1.0 } else { 1.0 };
            Vector2 { x: overlap_x * sign, y: 0.0 }
        } else {
            let sign: f32 = if self_cy < other_cy { -1.0 } else { 1.0 };
            Vector2 { x: 0.0, y: overlap_y * sign }
        }
    }

    pub fn point_in_bound(&self, point: Vector2) -> bool {
        (self.x0 < point.x && point.x < self.x1) && (self.y0 < point.y && point.y < self.y1)
    }

    pub fn point_intersects(&self, point: Vector2) -> bool {
        (self.x0 <= point.x && point.x <= self.x1) && (self.y0 <= point.y && point.y <= self.y1)
    }

    pub fn inflate(&self, factor: Vector2) -> BoundingBox {
        let halve: Vector2 = factor / 2f32;
        Self {
            x0: self.x0 - halve.x,
            x1: self.x1 + halve.x,
            y0: self.y0 - halve.y,
            y1: self.y1 + halve.y,
        }
    }

    pub fn union(&self, other: BoundingBox) -> BoundingBox {
        BoundingBox {
            x0: self.x0.min(other.x0),
            y0: self.y0.min(other.y0),
            x1: self.x1.max(other.x1),
            y1: self.y1.max(other.y1),
        }
    }

    pub fn translated(&self, delta: Vector2) -> BoundingBox {
        BoundingBox {
            x0: self.x0 + delta.x,
            y0: self.y0 + delta.y,
            x1: self.x1 + delta.x,
            y1: self.y1 + delta.y,
        }
    }

    #[inline]
    pub fn center(&self) -> Vector2 {
        Vector2::new((self.x0 + self.x1) * 0.5, (self.y0 + self.y1) * 0.5)
    }

    #[inline]
    pub fn width(&self) -> f32 {
        self.x1 - self.x0
    }

    #[inline]
    pub fn height(&self) -> f32 {
        self.y1 - self.y0
    }
}
