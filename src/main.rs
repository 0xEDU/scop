mod camera;
mod demo;
pub mod geometry;
mod input;

mod renderer;
mod shader;

use camera::Camera;
use geometry::Mat4;
use glfw::{Context, Glfw, GlfwReceiver, PWindow, WindowEvent};
use std::ptr;

const WINDOW_WIDTH: u32 = 1920;
const WINDOW_HEIGHT: u32 = 1080;

fn create_configured_window(
    glfw: &mut Glfw,
) -> Result<(PWindow, GlfwReceiver<(f64, WindowEvent)>), String> {
    glfw.window_hint(glfw::WindowHint::ContextVersionMajor(3));
    glfw.window_hint(glfw::WindowHint::ContextVersionMinor(3));
    glfw.window_hint(glfw::WindowHint::OpenGlProfile(
        glfw::OpenGlProfileHint::Core,
    ));

    let (mut window, events) = glfw
        .create_window(
            WINDOW_WIDTH,
            WINDOW_HEIGHT,
            "scop",
            glfw::WindowMode::Windowed,
        )
        .ok_or("Could not create OpenGL 3.3 window")?;
    window.set_key_polling(true);
    window.set_cursor_pos_polling(true);
    window.set_cursor_mode(glfw::CursorMode::Disabled);
    window.set_scroll_polling(true);
    window.make_current();

    gl::load_with(|symbol| {
        window
            .get_proc_address(symbol)
            .map_or(ptr::null(), |f| f as *const _)
    });

    Ok((window, events))
}

fn main() -> Result<(), String> {
    let mut glfw = glfw::init(glfw::log_errors).map_err(|e| e.to_string())?;
    let (mut window, events) = create_configured_window(&mut glfw)?;
    let mut cam = Camera::new(WINDOW_WIDTH, WINDOW_HEIGHT);
    let demo = demo::Demo::new()?;
    let mut input = input::Input::default();
    let mut last_frame = glfw.get_time();
    while !window.should_close() {
        glfw.poll_events();
        input.handle_events(&mut window, &events, &mut cam);
        let (width, height) = window.get_framebuffer_size();
        if window.is_iconified() || width <= 0 || height <= 0 {
            if !window.should_close() {
                glfw.wait_events();
            }
            last_frame = glfw.get_time();
            continue;
        }
        let now = glfw.get_time();
        input::handle_movement(&window, &mut cam, (now - last_frame) as f32);
        last_frame = now;
        let projection = Mat4::perspective(
            cam.fov.to_radians(),
            width as f32 / height as f32,
            0.1,
            100.,
        );
        demo.draw(&cam, &projection, width, height);
        window.swap_buffers();
    }
    Ok(())
}
