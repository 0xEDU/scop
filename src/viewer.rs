use crate::{
    camera::Camera,
    geometry::{Mat4, Vec3, Vertex},
    io::{Input, Window},
    renderer::Renderer,
    shader::Shader,
};
use std::{f32::consts::FRAC_PI_2, time::Instant};

fn initial_orientation(vertices: &[Vertex]) -> Mat4 {
    // The mesh is centered on its bounds. Show the wider horizontal axis.
    let (x, z) = vertices.iter().fold((0_f32, 0_f32), |(x, z), v| {
        (x.max(v.position.x.abs()), z.max(v.position.z.abs()))
    });
    if z > x {
        Mat4::rotation(Vec3::new(0., 1., 0.), FRAC_PI_2)
    } else {
        Mat4::identity()
    }
}

fn camera_distance(fov: f32, aspect: f32) -> f32 {
    let vertical = fov * 0.5;
    let horizontal = (vertical.tan() * aspect).atan();
    // Leave room around the unit sphere in both dimensions.
    1.1 / vertical.min(horizontal).sin()
}

pub fn run(vertices: &[Vertex]) -> Result<(), String> {
    // Drop the GPU resources before destroying the window and its context.
    let mut window = Window::new(1280, 720, "scop")?;
    let shader = Shader::new(
        include_str!("shaders/vertex.glsl"),
        include_str!("shaders/fragment.glsl"),
    )?;
    let renderer = Renderer::new(vertices)?;
    let model = initial_orientation(vertices);
    let mut camera = Camera::new();
    let (width, height) = window.framebuffer_size();
    let aspect = if width > 0 && height > 0 {
        width as f32 / height as f32
    } else {
        1280. / 720.
    };
    camera.camera_position.z = -camera_distance(camera.fov.to_radians(), aspect);
    let mut input = Input::default();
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
        renderer.begin_frame(width, height);
        renderer.set_wireframe(input.wireframe);
        shader.use_program();
        shader.set_matrix(c"view", &camera.look_at());
        shader.set_matrix(c"projection", &projection);
        shader.set_matrix(c"model", &model);
        renderer.draw();
        window.present();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faces_the_widest_side_towards_the_camera() {
        let vertex = |x, z| Vertex::new(Vec3::new(x, 0., z), Vec3::default(), [0.; 2]);
        let turn = initial_orientation(&[vertex(0.2, -1.)]);
        let axis = turn.transform_vector(Vec3::new(0., 0., 1.));
        assert!((axis - Vec3::new(1., 0., 0.)).length() < 1e-5);
        assert_eq!(initial_orientation(&[vertex(-1., 0.2)]), Mat4::identity());
    }

    #[test]
    fn sphere_fits_landscape_and_portrait_views() {
        let fov = 45_f32.to_radians();
        for aspect in [16. / 9., 1., 0.5] {
            let distance = camera_distance(fov, aspect);
            let half_angle = (1. / distance).asin();
            assert!(half_angle < fov / 2.);
            assert!(half_angle.tan() < (fov / 2.).tan() * aspect);
            assert!(distance - 1. > 0.1 && distance + 1. < 100.);
        }
    }
}
