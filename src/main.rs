mod camera;
mod demo;
pub mod geometry;
mod io;
mod renderer;
mod shader;

use camera::Camera;
use demo::Demo;
use geometry::Mat4;
use io::{Input, Window};
use std::time::Instant;

fn main() -> Result<(), String> {
    // The context must outlive the demo's GPU resources.
    let mut window = Window::new(1920, 1080, "scop")?;
    let mut input = Input::default();
    let mut camera = Camera::new();
    let demo = Demo::new()?;
    let mut last_frame = Instant::now();

    while !window.should_close() {
        window.poll_events(&mut input);
        if window.should_close() {
            break;
        }
        if window.is_minimized() {
            window.wait_events();
            last_frame = Instant::now();
            continue;
        }
        let now = Instant::now();
        let dt = (now - last_frame).as_secs_f32();
        last_frame = now;
        camera.rotate(input.mouse_delta);
        camera.zoom(input.scroll_delta);
        camera.move_by(input.forward, input.right, dt);
        let (width, height) = window.framebuffer_size();
        let projection = Mat4::perspective(
            camera.fov.to_radians(),
            width as f32 / height as f32,
            0.1,
            100.,
        );
        demo.draw(&camera, &projection, width, height, input.wireframe);
        window.present();
    }
    Ok(())
}
