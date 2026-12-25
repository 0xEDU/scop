use super::Input;
use glfw::{Action, Context, CursorMode, Glfw, GlfwReceiver, Key, PWindow, WindowEvent};
use std::ptr;

pub struct Window {
    window: PWindow,
    events: GlfwReceiver<(f64, WindowEvent)>,
    glfw: Glfw,
}

impl Window {
    pub fn new(width: u32, height: u32, title: &str) -> Result<Self, String> {
        let mut glfw = glfw::init(glfw::log_errors).map_err(|e| e.to_string())?;
        glfw.window_hint(glfw::WindowHint::ContextVersionMajor(3));
        glfw.window_hint(glfw::WindowHint::ContextVersionMinor(3));
        glfw.window_hint(glfw::WindowHint::OpenGlProfile(
            glfw::OpenGlProfileHint::Core,
        ));

        let (mut window, events) = glfw
            .create_window(width, height, title, glfw::WindowMode::Windowed)
            .ok_or("Could not create OpenGL 3.3 window")?;
        window.set_key_polling(true);
        window.set_focus_polling(true);
        window.set_cursor_pos_polling(true);
        window.set_cursor_mode(glfw::CursorMode::Disabled);
        window.set_scroll_polling(true);
        window.make_current();

        gl::load_with(|symbol| {
            window
                .get_proc_address(symbol)
                .map_or(ptr::null(), |f| f as *const _)
        });

        Ok(Self {
            window,
            events,
            glfw,
        })
    }

    pub fn should_close(&self) -> bool {
        self.window.should_close()
    }

    pub fn poll_events(&mut self, input: &mut Input) {
        self.glfw.poll_events();
        input.begin_frame(|key| self.window.get_key(key) == Action::Press);
        for (_, event) in glfw::flush_messages(&self.events) {
            match event {
                WindowEvent::Key(Key::Escape, _, Action::Press, _) => {
                    self.window.set_should_close(true)
                }
                WindowEvent::Key(Key::Enter, _, Action::Press, _) => {
                    self.window.set_cursor_mode(CursorMode::Normal)
                }
                _ => input.handle(event),
            }
        }
    }

    pub fn framebuffer_size(&self) -> (i32, i32) {
        self.window.get_framebuffer_size()
    }

    pub fn is_minimized(&self) -> bool {
        let (w, h) = self.framebuffer_size();
        self.window.is_iconified() || w <= 0 || h <= 0
    }

    pub fn wait_events(&mut self) {
        self.glfw.wait_events();
    }

    pub fn present(&mut self) {
        self.window.swap_buffers();
    }
}
