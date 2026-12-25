use crate::geometry::{Mat4, Vec3};

pub struct Camera {
    pub fov: f32,
    pub camera_position: Vec3,
    pub camera_front: Vec3,
    camera_up: Vec3,
    sensitivity: f32,
    yaw: f32,
    pitch: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self::new()
    }
}

impl Camera {
    pub fn new() -> Self {
        Self {
            camera_position: Vec3::new(0., 0., -3.),
            camera_front: Vec3::new(0., 0., -1.),
            camera_up: Vec3::new(0., 1., 0.),
            fov: 45.0,
            sensitivity: 0.1,
            yaw: -90.,
            pitch: 0.,
        }
    }

    pub fn look_at(&self) -> Mat4 {
        Mat4::look_at(
            self.camera_position,
            self.camera_position - self.camera_front,
            self.camera_up,
        )
    }

    pub fn rotate(&mut self, [dx, dy]: [f32; 2]) {
        if dx == 0. && dy == 0. {
            return;
        }
        self.yaw += dx * self.sensitivity;
        self.pitch += dy * self.sensitivity;
        self.pitch = self.pitch.clamp(-89., 89.);
        let (sy, cy) = self.yaw.to_radians().sin_cos();
        let (sp, cp) = self.pitch.to_radians().sin_cos();
        self.camera_front = Vec3::new(cy * cp, sp, sy * cp).normalize();
        let right = self.camera_front.cross(Vec3::new(0., 1., 0.)).normalize();
        self.camera_up = right.cross(self.camera_front).normalize();
    }

    pub fn zoom(&mut self, yoffset: f32) {
        self.fov = (self.fov - yoffset).clamp(1., 45.);
    }

    pub fn move_by(&mut self, forward: f32, right: f32, dt: f32) {
        let speed = 2.5 * dt;
        let right_axis = self.camera_up.cross(self.camera_front).normalize();
        self.camera_position =
            self.camera_position + (right_axis * right - self.camera_front * forward) * speed;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn movement_depends_on_elapsed_time() {
        let mut a = Camera::new();
        let mut b = Camera::new();
        a.move_by(1., 0., 1.);
        for _ in 0..60 {
            b.move_by(1., 0., 1. / 60.);
        }
        assert!((a.camera_position - b.camera_position).length() < 1e-5);
        assert_eq!(a.camera_position, Vec3::new(0., 0., -0.5));
    }

    #[test]
    fn cursor_deltas_rotate_and_clamp_pitch() {
        let mut cam = Camera::new();
        cam.rotate([900., 0.]);
        assert!((cam.camera_front - Vec3::new(1., 0., 0.)).length() < 1e-5);
        cam.rotate([0., -1000.]);
        assert_eq!(cam.pitch, -89.);
        assert!(cam.camera_front.dot(cam.camera_up).abs() < 1e-5);
    }

    #[test]
    fn zoom_stays_in_projection_range() {
        let mut cam = Camera::new();
        cam.zoom(100.);
        assert_eq!(cam.fov, 1.);
        cam.zoom(-100.);
        assert_eq!(cam.fov, 45.);
    }
}
