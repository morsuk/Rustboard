use crate::math::vector2::Vector2;

/// rpw major 2x2 matrix `[[a, b], [c, d]]` (linear transforms only, no translation).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Matrix2x2 {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
}

impl Default for Matrix2x2 {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Matrix2x2 {
    pub const IDENTITY: Matrix2x2 = Matrix2x2 { a: 1.0, b: 0.0, c: 0.0, d: 1.0 };

    pub fn scale(sx: f32, sy: f32) -> Matrix2x2 {
        Matrix2x2 { a: sx, b: 0.0, c: 0.0, d: sy }
    }

    pub fn rotation(radians: f32) -> Matrix2x2 {
        let (s, c) = radians.sin_cos();
        Matrix2x2 { a: c, b: -s, c: s, d: c }
    }

    pub fn rotation_degrees(degrees: f32) -> Matrix2x2 {
        Self::rotation(degrees.to_radians())
    }

    pub fn determinant(&self) -> f32 {
        self.a * self.d - self.b * self.c
    }

    pub fn transpose(&self) -> Matrix2x2 {
        Matrix2x2 { a: self.a, b: self.c, c: self.b, d: self.d }
    }

    pub fn inverse(&self) -> Option<Matrix2x2> {
        let det = self.determinant();
        if det.abs() <= f32::EPSILON {
            return None;
        }
        let inv = 1.0 / det;
        Some(Matrix2x2 { a: self.d * inv, b: -self.b * inv, c: -self.c * inv, d: self.a * inv })
    }

    /// Rotates `point` by `degrees` around `center`.
    pub fn rotate_degrees_around(degrees: f32, point: Vector2, center: Vector2) -> Vector2 {
        Self::rotation_degrees(degrees) * (point - center) + center
    }
}

impl std::ops::Mul for Matrix2x2 {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        Matrix2x2 {
            a: self.a * rhs.a + self.b * rhs.c,
            b: self.a * rhs.b + self.b * rhs.d,
            c: self.c * rhs.a + self.d * rhs.c,
            d: self.c * rhs.b + self.d * rhs.d,
        }
    }
}

impl std::ops::Mul<Vector2> for Matrix2x2 {
    type Output = Vector2;
    fn mul(self, v: Vector2) -> Vector2 {
        Vector2::new(self.a * v.x + self.b * v.y, self.c * v.x + self.d * v.y)
    }
}
