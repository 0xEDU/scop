use crate::camera::Camera;
use glfw::{Action, CursorMode, GlfwReceiver, Key, Window, WindowEvent};

#[derive(Default)]
pub struct Input {
    wireframe: bool,
}

impl Input {
    pub fn handle_events(
        &mut self,
        window: &mut Window,
        events: &GlfwReceiver<(f64, WindowEvent)>,
        cam: &mut Camera,
    ) {
        for (_, event) in glfw::flush_messages(events) {
            match event {
                WindowEvent::Key(Key::Escape, _, Action::Press, _) => window.set_should_close(true),
                WindowEvent::Key(Key::Enter, _, Action::Press, _) => {
                    window.set_cursor_mode(CursorMode::Normal)
                }
                WindowEvent::Key(Key::P, _, Action::Press, _) => {
                    self.wireframe = !self.wireframe;
                    let mode = if self.wireframe { gl::LINE } else { gl::FILL };
                    unsafe { gl::PolygonMode(gl::FRONT_AND_BACK, mode) }
                }
                WindowEvent::CursorPos(x, y) => cam.handle_cursor(x as f32, y as f32),
                WindowEvent::Scroll(_, y) => cam.handle_scroll(y as f32),
                _ => {}
            }
        }
    }
}

pub fn handle_movement(window: &Window, cam: &mut Camera, dt: f32) {
    let pressed = |key| {
        if window.get_key(key) == Action::Press {
            1.
        } else {
            0.
        }
    };
    cam.move_by(
        pressed(Key::W) - pressed(Key::S),
        pressed(Key::D) - pressed(Key::A),
        dt,
    );
}
