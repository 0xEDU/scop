use crate::{geometry::Vec3, matrices::Matrix};
pub struct Camera {
    pub fov: f32,
    pub camera_position: Vec3,
    pub camera_front: Vec3,
    camera_up: Vec3,
    sensitivity: f32,
    last_x: f32,
    last_y: f32,
    yaw: f32,
    pitch: f32,
    first_mouse: bool,
}

impl Camera {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            camera_position: Vec3::new(0., 0., -3.),
            camera_front: Vec3::new(0., 0., -1.),
            camera_up: Vec3::new(0., 1., 0.),
            fov: 45.0,
            sensitivity: 0.1,
            last_x: (width / 2) as f32,
            last_y: (height / 2) as f32,
            yaw: -90.,
            pitch: 0.,
            first_mouse: true,
        }
    }

    pub fn look_at(&self) -> Matrix {
        Matrix::look_at(
            self.camera_position,
            self.camera_position - self.camera_front,
            self.camera_up,
        )
    }

    pub fn handle_cursor(&mut self, xpos: f32, ypos: f32) {
        if self.first_mouse {
            self.last_x = xpos;
            self.last_y = ypos;
            self.first_mouse = false;
        }
        let xoffset = xpos - self.last_x;
        let yoffset = self.last_y - ypos;
        self.last_x = xpos;
        self.last_y = ypos;
        self.yaw += xoffset * self.sensitivity;
        self.pitch -= yoffset * self.sensitivity;
        self.pitch = self.pitch.clamp(-89., 89.);
        let (sy, cy) = self.yaw.to_radians().sin_cos();
        let (sp, cp) = self.pitch.to_radians().sin_cos();
        self.camera_front = Vec3::new(cy * cp, sp, sy * cp).normalize();
        let right = self.camera_front.cross(Vec3::new(0., 1., 0.)).normalize();
        self.camera_up = right.cross(self.camera_front).normalize();
    }

    pub fn handle_scroll(&mut self, yoffset: f32) {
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
        let mut a = Camera::new(800, 600);
        let mut b = Camera::new(800, 600);
        a.move_by(1., 0., 1.);
        for _ in 0..60 {
            b.move_by(1., 0., 1. / 60.);
        }
        assert!((a.camera_position - b.camera_position).length() < 1e-5);
        assert_eq!(a.camera_position, Vec3::new(0., 0., -0.5));
    }

    #[test]
    fn zoom_stays_in_projection_range() {
        let mut cam = Camera::new(800, 600);
        cam.handle_scroll(100.);
        assert_eq!(cam.fov, 1.);
        cam.handle_scroll(-100.);
        assert_eq!(cam.fov, 45.);
    }
}
