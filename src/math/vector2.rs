#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vector2 {
    pub x: f32,
    pub y: f32,
}

impl Vector2 {
    pub const ZERO: Vector2 = Vector2 { x: 0.0, y: 0.0 };
    pub const ONE: Vector2 = Vector2 { x: 1.0, y: 1.0 };

    #[inline]
    pub fn new(x: f32, y: f32) -> Vector2 {
        Vector2 { x, y }
    }

    #[inline]
    pub fn from_f64(x: f64, y: f64) -> Vector2 {
        Vector2 { x: x as f32, y: y as f32 }
    }

    #[inline]
    pub fn dot(self, other: Vector2) -> f32 {
        self.x * other.x + self.y * other.y
    }

    #[inline]
    pub fn magnitude_squared(&self) -> f32 {
        (self.x * self.x) + (self.y * self.y)
    }

    #[inline]
    pub fn magnitude(&self) -> f32 {
        self.magnitude_squared().sqrt()
    }

    #[inline]
    pub fn distance(self, other: Vector2) -> f32 {
        (other - self).magnitude()
    }

    pub fn normalized(self) -> Vector2 {
        let m = self.magnitude();
        if m <= f32::EPSILON { Vector2::ZERO } else { self / m }
    }

    #[inline]
    pub fn lerp(self, other: Vector2, t: f32) -> Vector2 {
        self + (other - self) * t
    }

    #[inline]
    pub fn midpoint(self, other: Vector2) -> Vector2 {
        (self + other) * 0.5f32
    }

    pub fn rotated(self, radians: f32) -> Vector2 {
        let (s, c) = radians.sin_cos();
        Vector2::new(self.x * c - self.y * s, self.x * s + self.y * c)
    }

    pub fn rotated_around(self, center: Vector2, radians: f32) -> Vector2 {
        (self - center).rotated(radians) + center
    }

    pub fn distance_to_segment(self, a: Vector2, b: Vector2) -> f32 {
        let ab = b - a;
        let len2 = ab.magnitude_squared();
        if len2 <= f32::EPSILON {
            return self.distance(a);
        }
        let t = ((self - a).dot(ab) / len2).clamp(0.0, 1.0);
        self.distance(a + ab * t)
    }
}

impl core::ops::Add for Vector2 {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Vector2 { x: self.x + other.x, y: self.y + other.y }
    }
}

impl core::ops::Sub for Vector2 {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Vector2 { x: self.x - other.x, y: self.y - other.y }
    }
}

impl core::ops::Neg for Vector2 {
    type Output = Self;
    fn neg(self) -> Self {
        Vector2 { x: -self.x, y: -self.y }
    }
}

impl core::ops::Mul<f32> for Vector2 {
    type Output = Self;
    fn mul(self, other: f32) -> Self {
        Vector2 { x: self.x * other, y: self.y * other }
    }
}

impl core::ops::Mul<i32> for Vector2 {
    type Output = Self;
    fn mul(self, other: i32) -> Self {
        Vector2 { x: self.x * other as f32, y: self.y * other as f32 }
    }
}

impl core::ops::Div<f32> for Vector2 {
    type Output = Self;
    fn div(self, other: f32) -> Self {
        Vector2 { x: self.x / other, y: self.y / other }
    }
}

impl core::ops::AddAssign for Vector2 {
    fn add_assign(&mut self, other: Self) {
        self.x += other.x;
        self.y += other.y;
    }
}

impl core::ops::SubAssign for Vector2 {
    fn sub_assign(&mut self, other: Self) {
        self.x -= other.x;
        self.y -= other.y;
    }
}

impl core::ops::MulAssign<f32> for Vector2 {
    fn mul_assign(&mut self, other: f32) {
        self.x *= other;
        self.y *= other;
    }
}

impl core::ops::DivAssign<f32> for Vector2 {
    fn div_assign(&mut self, other: f32) {
        self.x /= other;
        self.y /= other;
    }
}

impl core::ops::Mul<Vector2> for Vector2 {
    type Output = f32;
    fn mul(self, other: Vector2) -> f32 {
        self.dot(other)
    }
}
