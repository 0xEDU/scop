use glfw::{Action, Key, WindowEvent};

#[derive(Default)]
pub struct Input {
    pub forward: f32,
    pub right: f32,
    pub mouse_delta: [f32; 2],
    pub scroll_delta: f32,
    pub wireframe: bool,
    cursor: Option<[f64; 2]>,
}

impl Input {
    pub(super) fn begin_frame(&mut self, pressed: impl Fn(Key) -> bool) {
        let axis = |positive, negative| (pressed(positive) as i8 - pressed(negative) as i8) as f32;
        self.forward = axis(Key::W, Key::S);
        self.right = axis(Key::D, Key::A);
        self.mouse_delta = [0.; 2];
        self.scroll_delta = 0.;
    }

    pub(super) fn handle(&mut self, event: WindowEvent) {
        match event {
            WindowEvent::Key(Key::P, _, Action::Press, _) => self.wireframe = !self.wireframe,
            WindowEvent::CursorPos(x, y) => {
                if let Some([last_x, last_y]) = self.cursor.replace([x, y]) {
                    self.mouse_delta[0] += (x - last_x) as f32;
                    self.mouse_delta[1] += (y - last_y) as f32;
                }
            }
            WindowEvent::Scroll(_, y) => self.scroll_delta += y as f32,
            WindowEvent::Focus(false) => self.cursor = None,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_presses_toggle_wireframe() {
        let mut input = Input::default();
        let key = |action| WindowEvent::Key(Key::P, 0, action, glfw::Modifiers::empty());
        input.handle(key(Action::Press));
        input.handle(key(Action::Repeat));
        input.handle(key(Action::Release));
        input.begin_frame(|_| false);
        assert!(input.wireframe);
        input.handle(key(Action::Press));
        assert!(!input.wireframe);
    }
    #[test]
    fn deltas_accumulate_then_reset_while_cursor_position_persists() {
        let mut input = Input::default();
        input.handle(WindowEvent::CursorPos(10., 11.));
        input.handle(WindowEvent::CursorPos(14., 12.));
        input.handle(WindowEvent::CursorPos(11., 8.));
        input.handle(WindowEvent::Scroll(0., 2.));
        input.handle(WindowEvent::Scroll(0., -1.));
        assert_eq!(input.mouse_delta, [1., -3.]);
        assert_eq!(input.scroll_delta, 1.);
        input.begin_frame(|_| false);
        assert_eq!(input.mouse_delta, [0., 0.]);
        assert_eq!(input.scroll_delta, 0.);
        input.handle(WindowEvent::CursorPos(12., 10.));
        assert_eq!(input.mouse_delta, [1., 2.]);
    }
    #[test]
    fn opposing_keys_cancel() {
        let mut input = Input::default();
        input.begin_frame(|key| matches!(key, Key::W | Key::S | Key::A));
        assert_eq!((input.forward, input.right), (0., -1.));
        input.begin_frame(|key| matches!(key, Key::W | Key::D));
        assert_eq!((input.forward, input.right), (1., 1.));
    }
}
