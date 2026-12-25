use crate::{
    camera::Camera,
    matrices::Matrix,
    renderer::{Renderer, Texture, Vertex},
    shader::Shader,
    tuple::{normalize, vector, Tuple},
};
use std::ffi::CString;

pub struct Demo {
    renderer: Renderer,
    shader: Shader,
    light: Shader,
    diffuse: Texture,
    specular: Texture,
    cubes: [Tuple; 10],
    lights: [Tuple; 4],
}

impl Demo {
    pub fn new() -> Result<Self, String> {
        let cube_positions = [
            vector(0.0, 0.0, 0.0),
            vector(2.0, 5.0, -15.0),
            vector(-1.5, -2.2, -2.5),
            vector(-3.8, -2.0, -12.3),
            vector(2.4, -0.4, -3.5),
            vector(-1.7, 3.0, -7.5),
            vector(1.3, -2.0, -2.5),
            vector(1.5, 2.0, -2.5),
            vector(1.5, 0.2, -1.5),
            vector(-1.3, 1.0, -1.5),
        ];
        let point_light_positions = [
            vector(0.7, 0.2, 2.0),
            vector(2.3, -3.3, -4.0),
            vector(-4.0, 2.0, -12.0),
            vector(0.0, 0.0, -3.0),
        ];

        let shader = Shader::new(
            "./src/shaders/vertex.shader",
            "./src/shaders/fragment.shader",
        )?;
        let light_shader = Shader::new(
            "./src/shaders/light_vertex.shader",
            "./src/shaders/light_fragment.shader",
        )?;

        let diffuse = Texture::load("resources/container2.png")?;
        let specular = Texture::load("resources/container2_specular.png")?;
        shader.use_program();
        shader.set_int(c"material.diffuse", 0);
        shader.set_int(c"material.specular", 1);
        shader.set_float(c"material.shininess", 32.);
        shader.set_vector(c"dirLight.direction", -0.2, -1., -0.3);
        shader.set_vector(c"dirLight.ambient", 0.05, 0.05, 0.05);
        shader.set_vector(c"dirLight.diffuse", 0.4, 0.4, 0.4);
        shader.set_vector(c"dirLight.specular", 0.5, 0.5, 0.5);
        for (i, position) in point_light_positions.iter().enumerate() {
            let uniform = |field: &str| CString::new(format!("pointLights[{i}].{field}")).unwrap();
            shader.set_tuple(&uniform("position"), *position);
            shader.set_vector(&uniform("ambient"), 0.05, 0.05, 0.05);
            shader.set_vector(&uniform("diffuse"), 0.8, 0.8, 0.8);
            shader.set_vector(&uniform("specular"), 1., 1., 1.);
            shader.set_float(&uniform("constant"), 1.);
            shader.set_float(&uniform("linear"), 0.09);
            shader.set_float(&uniform("quadratic"), 0.032);
        }
        Ok(Self {
            renderer: Renderer::new(&cube_vertices())?,
            shader,
            light: light_shader,
            diffuse,
            specular,
            cubes: cube_positions,
            lights: point_light_positions,
        })
    }

    pub fn draw(&self, cam: &Camera, projection: &Matrix, width: i32, height: i32) {
        self.renderer.begin_frame(width, height);
        let view = cam.look_at();
        for shader in [&self.light, &self.shader] {
            shader.use_program();
            shader.set_matrix(c"view", &view);
            shader.set_matrix(c"projection", projection);
        }
        self.shader.use_program();
        self.shader.set_tuple(c"viewPos", cam.camera_position);
        self.diffuse.bind(0);
        self.specular.bind(1);
        let axis = normalize(vector(1., 0.3, 0.5));
        for (i, position) in self.cubes.iter().enumerate() {
            let rotation = Matrix::from_axis_angle(axis, (20. * i as f32).to_radians());
            self.renderer.draw(
                &self.shader,
                &(Matrix::from_translation(*position) * rotation),
            );
        }
        for position in self.lights {
            self.renderer.draw(
                &self.light,
                &(Matrix::from_translation(position) * Matrix::from_scale(0.2)),
            );
        }
    }
}

fn cube_vertices() -> [Vertex; 36] {
    let vertices: [f32; 288] = [
        // positions          // normals           // texture coords
        -0.5, -0.5, -0.5, 0.0, 0.0, -1.0, 0.0, 0.0, 0.5, -0.5, -0.5, 0.0, 0.0, -1.0, 1.0, 0.0, 0.5,
        0.5, -0.5, 0.0, 0.0, -1.0, 1.0, 1.0, 0.5, 0.5, -0.5, 0.0, 0.0, -1.0, 1.0, 1.0, -0.5, 0.5,
        -0.5, 0.0, 0.0, -1.0, 0.0, 1.0, -0.5, -0.5, -0.5, 0.0, 0.0, -1.0, 0.0, 0.0, -0.5, -0.5,
        0.5, 0.0, 0.0, 1.0, 0.0, 0.0, 0.5, -0.5, 0.5, 0.0, 0.0, 1.0, 1.0, 0.0, 0.5, 0.5, 0.5, 0.0,
        0.0, 1.0, 1.0, 1.0, 0.5, 0.5, 0.5, 0.0, 0.0, 1.0, 1.0, 1.0, -0.5, 0.5, 0.5, 0.0, 0.0, 1.0,
        0.0, 1.0, -0.5, -0.5, 0.5, 0.0, 0.0, 1.0, 0.0, 0.0, -0.5, 0.5, 0.5, -1.0, 0.0, 0.0, 1.0,
        0.0, -0.5, 0.5, -0.5, -1.0, 0.0, 0.0, 1.0, 1.0, -0.5, -0.5, -0.5, -1.0, 0.0, 0.0, 0.0, 1.0,
        -0.5, -0.5, -0.5, -1.0, 0.0, 0.0, 0.0, 1.0, -0.5, -0.5, 0.5, -1.0, 0.0, 0.0, 0.0, 0.0,
        -0.5, 0.5, 0.5, -1.0, 0.0, 0.0, 1.0, 0.0, 0.5, 0.5, 0.5, 1.0, 0.0, 0.0, 1.0, 0.0, 0.5, 0.5,
        -0.5, 1.0, 0.0, 0.0, 1.0, 1.0, 0.5, -0.5, -0.5, 1.0, 0.0, 0.0, 0.0, 1.0, 0.5, -0.5, -0.5,
        1.0, 0.0, 0.0, 0.0, 1.0, 0.5, -0.5, 0.5, 1.0, 0.0, 0.0, 0.0, 0.0, 0.5, 0.5, 0.5, 1.0, 0.0,
        0.0, 1.0, 0.0, -0.5, -0.5, -0.5, 0.0, -1.0, 0.0, 0.0, 1.0, 0.5, -0.5, -0.5, 0.0, -1.0, 0.0,
        1.0, 1.0, 0.5, -0.5, 0.5, 0.0, -1.0, 0.0, 1.0, 0.0, 0.5, -0.5, 0.5, 0.0, -1.0, 0.0, 1.0,
        0.0, -0.5, -0.5, 0.5, 0.0, -1.0, 0.0, 0.0, 0.0, -0.5, -0.5, -0.5, 0.0, -1.0, 0.0, 0.0, 1.0,
        -0.5, 0.5, -0.5, 0.0, 1.0, 0.0, 0.0, 1.0, 0.5, 0.5, -0.5, 0.0, 1.0, 0.0, 1.0, 1.0, 0.5,
        0.5, 0.5, 0.0, 1.0, 0.0, 1.0, 0.0, 0.5, 0.5, 0.5, 0.0, 1.0, 0.0, 1.0, 0.0, -0.5, 0.5, 0.5,
        0.0, 1.0, 0.0, 0.0, 0.0, -0.5, 0.5, -0.5, 0.0, 1.0, 0.0, 0.0, 1.0,
    ];

    std::array::from_fn(|i| {
        let v = &vertices[i * 8..];
        Vertex {
            position: [v[0], v[1], v[2]],
            normal: [v[3], v[4], v[5]],
            uv: [v[6], v[7]],
        }
    })
}
