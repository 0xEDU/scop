use std::ops::{Add, Div, Mul, Sub};

#[repr(C)]
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub fn dot(self, b: Self) -> f32 {
        self.x * b.x + self.y * b.y + self.z * b.z
    }

    pub fn cross(self, b: Self) -> Self {
        Self::new(
            self.y * b.z - self.z * b.y,
            self.z * b.x - self.x * b.z,
            self.x * b.y - self.y * b.x,
        )
    }

    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }

    pub fn normalize(self) -> Self {
        let length = self.length();
        if length == 0. {
            self
        } else {
            self / length
        }
    }
}

impl Add for Vec3 {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self::new(self.x + b.x, self.y + b.y, self.z + b.z)
    }
}
impl Sub for Vec3 {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self::new(self.x - b.x, self.y - b.y, self.z - b.z)
    }
}
impl Mul<f32> for Vec3 {
    type Output = Self;
    fn mul(self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }
}
impl Div<f32> for Vec3 {
    type Output = Self;
    fn div(self, s: f32) -> Self {
        Self::new(self.x / s, self.y / s, self.z / s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arithmetic_is_componentwise() {
        let a = Vec3::new(1., 2., 3.);
        let b = Vec3::new(-2., 0., 1.);
        assert_eq!(a + b, Vec3::new(-1., 2., 4.));
        assert_eq!(a - b, Vec3::new(3., 2., 2.));
        assert_eq!(a * 2., Vec3::new(2., 4., 6.));
        assert_eq!(b / 2., Vec3::new(-1., 0., 0.5));
    }
    #[test]
    fn vector_operations_are_finite_and_orthogonal() {
        let zero = Vec3::default();
        assert_eq!(zero.normalize(), zero);
        let a = Vec3::new(3., 4., 0.);
        let b = Vec3::new(1., 2., 3.);
        assert_eq!(a.length(), 5.);
        assert!((a.normalize() - Vec3::new(0.6, 0.8, 0.)).length() < 1e-5);
        assert_eq!(a.dot(b), 11.);
        assert_eq!(a.cross(b), Vec3::new(12., -9., 2.));
        assert!(a.dot(a.cross(b)).abs() < 1e-5);
        assert!(b.dot(a.cross(b)).abs() < 1e-5);
    }
}
