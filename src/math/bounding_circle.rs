use crate::math::bounding_box::BoundingBox;
use crate::math::vector2::Vector2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundingCircle {
    pub x: f32,
    pub y: f32,
    pub r: f32,
}

impl BoundingCircle {
    pub fn new(x: f32, y: f32, radius: f32) -> Self {
        BoundingCircle { x, y, r: radius }
    }

    pub fn from_vector(center: Vector2, radius: f32) -> Self {
        BoundingCircle { x: center.x, y: center.y, r: radius }
    }

    #[inline]
    pub fn intersects(&self, other: BoundingCircle) -> bool {
        let dx: f32 = self.x - other.x;
        let dy: f32 = self.y - other.y;
        let radius_sum: f32 = self.r + other.r;
        (dx * dx + dy * dy) < (radius_sum * radius_sum)
    }

    #[inline]
    pub fn intersects_bounding_box(&self, bounding_box: BoundingBox) -> bool {
        let closest_x = self.x.clamp(bounding_box.x0, bounding_box.x1);
        let closest_y = self.y.clamp(bounding_box.y0, bounding_box.y1);
        let dx = self.x - closest_x;
        let dy = self.y - closest_y;
        (dx * dx + dy * dy) <= (self.r * self.r)
    }

    #[inline]
    pub fn center(&self) -> Vector2 {
        Vector2::new(self.x, self.y)
    }
}
