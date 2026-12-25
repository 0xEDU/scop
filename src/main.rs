mod camera;
mod demo;
mod matrices;
mod renderer;
mod shader;
mod tuple;

use camera::Camera;
use glfw::{Action, Context, Glfw, GlfwReceiver, Key, PWindow, WindowEvent};
use matrices::perspective;
use std::ptr;

const WINDOW_WIDTH: u32 = 1920;
const WINDOW_HEIGHT: u32 = 1080;

fn create_configured_window(glfw: &mut Glfw) -> (PWindow, GlfwReceiver<(f64, WindowEvent)>) {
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
        .expect("Failed to create GLFW window.");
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

    (window, events)
}

fn main() -> Result<(), String> {
    // Init OpenGL
    let mut glfw = glfw::init(glfw::fail_on_errors).unwrap();

    // Create a window
    let (mut window, events) = create_configured_window(&mut glfw);
    let mut cam = Camera::new(WINDOW_WIDTH, WINDOW_HEIGHT);
    let demo = demo::Demo::new()?;
    while !window.should_close() {
        cam.update_delta_time(glfw.get_time() as f32);
        let (width, height) = window.get_framebuffer_size();
        if width <= 0 || height <= 0 {
            glfw.wait_events();
            continue;
        }
        let projection = perspective(cam.fov, width as f32 / height as f32, 0.1, 100.);
        demo.draw(&cam, &projection, width, height);
        handle_keyboard_input(&mut window, &mut cam);
        handle_window_events(&mut window, &events, &mut cam);
        window.swap_buffers();
        glfw.poll_events();
    }

    Ok(())
}

fn handle_window_events(
    window: &mut glfw::Window,
    events: &GlfwReceiver<(f64, WindowEvent)>,
    cam: &mut Camera,
) {
    for (_, event) in glfw::flush_messages(events) {
        match event {
            glfw::WindowEvent::Key(Key::Escape, _, Action::Press, _) => {
                window.set_should_close(true)
            }
            glfw::WindowEvent::CursorPos(xpos, ypos) => {
                cam.handle_cursor(xpos as f32, ypos as f32);
            }
            glfw::WindowEvent::Scroll(_, yoffset) => {
                cam.handle_scroll(yoffset as f32);
            }
            _ => {}
        }
    }
}

fn handle_keyboard_input(window: &mut glfw::Window, cam: &mut Camera) {
    if window.get_key(Key::Enter) == Action::Press {
        window.set_cursor_mode(glfw::CursorMode::Normal);
    }

    cam.update_camera_speed();
    if window.get_key(Key::W) == Action::Press {
        cam.handle_w();
    }
    if window.get_key(Key::S) == Action::Press {
        cam.handle_s();
    }
    if window.get_key(Key::A) == Action::Press {
        cam.handle_a();
    }
    if window.get_key(Key::D) == Action::Press {
        cam.handle_d();
    }
    if window.get_key(Key::P) == Action::Press {
        // Draw wireframe polygons
        unsafe { gl::PolygonMode(gl::FRONT_AND_BACK, gl::LINE) };
    }
}
