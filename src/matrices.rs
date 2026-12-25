use std::ops;

use crate::tuple::cross;
use crate::tuple::dot;
use crate::tuple::normalize;
use crate::tuple::Tuple;
use crate::tuple::Vector;

/* Matrix declaration and implementation ==================================== */
/// Column-major data[column][row], uploaded to GLSL without transposition.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Matrix {
    pub data: [[f32; 4]; 4],
}

impl Matrix {
    /* Special constructors ------------------------------------------------ */
    pub fn new() -> Self {
        Matrix {
            data: [[0.0; 4]; 4],
        }
    }

    pub fn as_ptr(&self) -> *const f32 {
        &self.data[0][0]
    }

    pub fn identity() -> Self {
        let mut id: Matrix = Matrix::new();
        id.data[0][0] = 1.0;
        id.data[1][1] = 1.0;
        id.data[2][2] = 1.0;
        id.data[3][3] = 1.0;
        id
    }

    pub fn from_translation(v: Vector) -> Self {
        let mut m = Matrix::identity();
        m.data[3][0] = v.x;
        m.data[3][1] = v.y;
        m.data[3][2] = v.z;
        m
    }

    pub fn from_scale(scale: f32) -> Self {
        let mut m = Matrix::identity();
        m.data[0][0] = scale;
        m.data[1][1] = scale;
        m.data[2][2] = scale;
        m
    }

    pub fn from_axis_angle(axis: Vector, angle: f32) -> Self {
        let mut m = Matrix::new();
        let (s, c) = angle.sin_cos();
        let one_minus_cos = 1. - c;
        m.data[0][0] = one_minus_cos * axis.x * axis.x + c;
        m.data[0][1] = one_minus_cos * axis.x * axis.y + s * axis.z;
        m.data[0][2] = one_minus_cos * axis.x * axis.z - s * axis.y;
        m.data[1][0] = one_minus_cos * axis.x * axis.y - s * axis.z;
        m.data[1][1] = one_minus_cos * axis.y * axis.y + c;
        m.data[1][2] = one_minus_cos * axis.y * axis.z + s * axis.x;
        m.data[2][0] = one_minus_cos * axis.x * axis.z + s * axis.y;
        m.data[2][1] = one_minus_cos * axis.y * axis.z - s * axis.x;
        m.data[2][2] = one_minus_cos * axis.z * axis.z + c;
        m.data[3][3] = 1.;
        m
    }
    /* --------------------------------------------------------------------- */

    pub fn look_at(
        camera_position: Tuple,
        camera_target_position: Tuple,
        up_vector: Tuple,
    ) -> Self {
        let mut m = Matrix::identity();

        let camera_direction = normalize(camera_target_position - camera_position);
        let camera_right = normalize(cross(camera_direction, up_vector));
        let camera_up = cross(camera_right, camera_direction);

        m.data[0][0] = camera_right.x;
        m.data[1][0] = camera_right.y;
        m.data[2][0] = camera_right.z;

        m.data[0][1] = camera_up.x;
        m.data[1][1] = camera_up.y;
        m.data[2][1] = camera_up.z;

        m.data[0][2] = -camera_direction.x;
        m.data[1][2] = -camera_direction.y;
        m.data[2][2] = -camera_direction.z;

        m.data[3][0] = -dot(camera_position, camera_right);
        m.data[3][1] = -dot(camera_position, camera_up);
        m.data[3][2] = dot(camera_position, camera_direction);

        m
    }
    /* --------------------------------------------------------------------- */
}
/* ========================================================================== */

/* Operator overloads for Matrix ============================================ */
impl ops::Mul for Matrix {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        let mut product = Self::new();
        for col in 0..4 {
            for row in 0..4 {
                product.data[col][row] = (0..4).map(|k| self.data[k][row] * rhs.data[col][k]).sum();
            }
        }
        product
    }
}

impl ops::Mul<Tuple> for Matrix {
    type Output = Tuple;
    fn mul(self, rhs: Tuple) -> Tuple {
        let row = |i: usize| {
            self.data[0][i] * rhs.x
                + self.data[1][i] * rhs.y
                + self.data[2][i] * rhs.z
                + self.data[3][i] * rhs.w
        };
        Tuple {
            x: row(0),
            y: row(1),
            z: row(2),
            w: row(3),
        }
    }
}

pub fn perspective(fov: f32, aspect_ratio: f32, near: f32, far: f32) -> Matrix {
    let f = (fov.to_radians() * 0.5).tan().recip();
    let mut m = Matrix::new();
    m.data[0][0] = f / aspect_ratio;
    m.data[1][1] = f;
    m.data[2][2] = (far + near) / (near - far);
    m.data[3][2] = (2. * far * near) / (near - far);
    m.data[2][3] = -1.;
    m
}
/* ========================================================================== */

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tuple::{magnitude, point, vector};
    use std::f32::consts::FRAC_PI_2;

    fn close(a: Tuple, b: Tuple) {
        assert!(magnitude(a - b) < 1e-5, "{a:?} != {b:?}");
    }

    #[test]
    fn translation_affects_only_points() {
        let t = Matrix::from_translation(vector(1., 2., 3.));
        assert_eq!(t * Matrix::identity(), t);
        assert_eq!(Matrix::identity() * t, t);
        close(t * point(1., 0., 0.), point(2., 2., 3.));
        close(t * vector(1., 0., 0.), vector(1., 0., 0.));
    }

    #[test]
    fn rotations_follow_right_hand_rule() {
        let x = vector(1., 0., 0.);
        let y = vector(0., 1., 0.);
        let z = vector(0., 0., 1.);
        for (axis, v, expected) in [(x, y, z), (y, z, x), (z, x, y)] {
            close(Matrix::from_axis_angle(axis, FRAC_PI_2) * v, expected);
        }
        let r = Matrix::from_axis_angle(normalize(vector(1., 2., 3.)), 1.3);
        assert!((magnitude(r * x) - 1.).abs() < 1e-5);
    }

    #[test]
    fn composition_applies_rightmost_transform_first() {
        let t = Matrix::from_translation(vector(2., 0., 0.));
        let r = Matrix::from_axis_angle(vector(0., 0., 1.), FRAC_PI_2);
        let s = Matrix::from_scale(3.);
        close(t * r * s * point(1., 0., 0.), point(2., 3., 0.));
    }

    #[test]
    fn view_places_eye_at_origin_and_target_in_front() {
        let eye = point(3., 1., 0.);
        let target = point(0., 1., 0.);
        let view = Matrix::look_at(eye, target, vector(0., 1., 0.));
        close(view * eye, point(0., 0., 0.));
        close(view * target, point(0., 0., -3.));
    }

    #[test]
    fn perspective_maps_frustum_to_ndc() {
        let p = perspective(90., 2., 1., 10.);
        for (depth, z) in [(1., -1.), (10., 1.)] {
            let clip = p * point(2. * depth, depth, -depth);
            close(clip / clip.w, point(1., 1., z));
        }
    }

    #[test]
    fn vector_operations_are_finite_and_orthogonal() {
        let zero = vector(0., 0., 0.);
        close(normalize(zero), zero);
        let a = vector(3., 4., 0.);
        let b = vector(1., 2., 3.);
        close(normalize(a), vector(0.6, 0.8, 0.));
        assert!(dot(a, cross(a, b)).abs() < 1e-5);
        assert!(dot(b, cross(a, b)).abs() < 1e-5);
    }
}
