use super::Vec3;
use std::ops;

/// Column-major data[column][row], uploaded to GLSL without transposition.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat4 {
    data: [[f32; 4]; 4],
}

impl Mat4 {
    fn zero() -> Self {
        Mat4 {
            data: [[0.0; 4]; 4],
        }
    }

    pub fn as_ptr(&self) -> *const f32 {
        &self.data[0][0]
    }

    pub fn identity() -> Self {
        let mut id: Mat4 = Self::zero();
        id.data[0][0] = 1.0;
        id.data[1][1] = 1.0;
        id.data[2][2] = 1.0;
        id.data[3][3] = 1.0;
        id
    }

    pub fn translation(v: Vec3) -> Self {
        let mut m = Mat4::identity();
        m.data[3][0] = v.x;
        m.data[3][1] = v.y;
        m.data[3][2] = v.z;
        m
    }

    pub fn scale(scale: f32) -> Self {
        let mut m = Mat4::identity();
        m.data[0][0] = scale;
        m.data[1][1] = scale;
        m.data[2][2] = scale;
        m
    }

    pub fn rotation(axis: Vec3, angle: f32) -> Self {
        let mut m = Self::zero();
        let axis = axis.normalize();
        if axis == Vec3::default() {
            return Self::identity();
        }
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

    pub fn look_at(camera_position: Vec3, camera_target_position: Vec3, up_vector: Vec3) -> Self {
        let mut m = Mat4::identity();

        let camera_direction = (camera_target_position - camera_position).normalize();
        let camera_right = camera_direction.cross(up_vector).normalize();
        let camera_up = camera_right.cross(camera_direction);

        m.data[0][0] = camera_right.x;
        m.data[1][0] = camera_right.y;
        m.data[2][0] = camera_right.z;

        m.data[0][1] = camera_up.x;
        m.data[1][1] = camera_up.y;
        m.data[2][1] = camera_up.z;

        m.data[0][2] = -camera_direction.x;
        m.data[1][2] = -camera_direction.y;
        m.data[2][2] = -camera_direction.z;

        m.data[3][0] = -camera_position.dot(camera_right);
        m.data[3][1] = -camera_position.dot(camera_up);
        m.data[3][2] = camera_position.dot(camera_direction);

        m
    }
}

impl ops::Mul for Mat4 {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        Self {
            data: rhs.data.map(|column| self.transform(column)),
        }
    }
}

impl Mat4 {
    fn transform(self, v: [f32; 4]) -> [f32; 4] {
        std::array::from_fn(|row| (0..4).map(|col| self.data[col][row] * v[col]).sum())
    }

    fn affine(self, v: Vec3, w: f32) -> Vec3 {
        let [x, y, z, _] = self.transform([v.x, v.y, v.z, w]);
        Vec3::new(x, y, z)
    }

    /// Apply an affine transform, including its translation.
    pub fn transform_point(self, p: Vec3) -> Vec3 {
        self.affine(p, 1.)
    }

    /// Transform a direction without translating it.
    pub fn transform_vector(self, v: Vec3) -> Vec3 {
        self.affine(v, 0.)
    }

    pub fn perspective(fov_radians: f32, aspect_ratio: f32, near: f32, far: f32) -> Mat4 {
        let f = (fov_radians * 0.5).tan().recip();
        let mut m = Self::zero();
        m.data[0][0] = f / aspect_ratio;
        m.data[1][1] = f;
        m.data[2][2] = (far + near) / (near - far);
        m.data[3][2] = (2. * far * near) / (near - far);
        m.data[2][3] = -1.;
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::f32::consts::FRAC_PI_2;

    fn close(a: Vec3, b: Vec3) {
        assert!((a - b).length() < 1e-5, "{a:?} != {b:?}");
    }

    #[test]
    fn translation_affects_only_points() {
        let t = Mat4::translation(Vec3::new(1., 2., 3.));
        assert_eq!(t * Mat4::identity(), t);
        assert_eq!(Mat4::identity() * t, t);
        close(
            t.transform_point(Vec3::new(1., 0., 0.)),
            Vec3::new(2., 2., 3.),
        );
        close(
            t.transform_vector(Vec3::new(1., 0., 0.)),
            Vec3::new(1., 0., 0.),
        );
    }

    #[test]
    fn rotations_follow_right_hand_rule() {
        let x = Vec3::new(1., 0., 0.);
        let y = Vec3::new(0., 1., 0.);
        let z = Vec3::new(0., 0., 1.);
        for (axis, v, expected) in [(x, y, z), (y, z, x), (z, x, y)] {
            close(
                Mat4::rotation(axis, FRAC_PI_2).transform_vector(v),
                expected,
            );
        }
        let r = Mat4::rotation(Vec3::new(1., 2., 3.), 1.3);
        assert!((r.transform_vector(x).length() - 1.).abs() < 1e-5);
    }

    #[test]
    fn zero_axis_is_identity_and_scale_is_uniform() {
        assert_eq!(Mat4::rotation(Vec3::default(), 1.), Mat4::identity());
        close(
            Mat4::scale(2.).transform_point(Vec3::new(1., -2., 3.)),
            Vec3::new(2., -4., 6.),
        );
    }

    #[test]
    fn composition_applies_rightmost_transform_first() {
        let t = Mat4::translation(Vec3::new(2., 0., 0.));
        let r = Mat4::rotation(Vec3::new(0., 0., 1.), FRAC_PI_2);
        let s = Mat4::scale(3.);
        close(
            (t * r * s).transform_point(Vec3::new(1., 0., 0.)),
            Vec3::new(2., 3., 0.),
        );
    }

    #[test]
    fn view_places_eye_at_origin_and_target_in_front() {
        let eye = Vec3::new(3., 1., 0.);
        let target = Vec3::new(0., 1., 0.);
        let view = Mat4::look_at(eye, target, Vec3::new(0., 1., 0.));
        close(view.transform_point(eye), Vec3::new(0., 0., 0.));
        close(view.transform_point(target), Vec3::new(0., 0., -3.));
    }

    #[test]
    fn perspective_maps_frustum_to_ndc() {
        let p = Mat4::perspective(FRAC_PI_2, 2., 1., 10.);
        for (depth, z) in [(1., -1.), (10., 1.)] {
            let [x, y, d, w] = p.transform([2. * depth, depth, -depth, 1.]);
            close(Vec3::new(x, y, d) / w, Vec3::new(1., 1., z));
        }
    }
}
