use crate::{
    geometry::{Mat4, Vertex},
    shader::Shader,
};
use std::mem::{offset_of, size_of, size_of_val};

pub struct Renderer {
    vao: u32,
    vbo: u32,
    count: i32,
}

impl Renderer {
    pub fn new(vertices: &[Vertex]) -> Result<Self, String> {
        let count = vertices.len().try_into().map_err(|_| "Too many vertices")?;
        let mut mesh = Self {
            vao: 0,
            vbo: 0,
            count,
        };
        unsafe {
            gl::Enable(gl::DEPTH_TEST);
            gl::GenVertexArrays(1, &mut mesh.vao);
            gl::GenBuffers(1, &mut mesh.vbo);
            gl::BindVertexArray(mesh.vao);
            gl::BindBuffer(gl::ARRAY_BUFFER, mesh.vbo);
            gl::BufferData(
                gl::ARRAY_BUFFER,
                size_of_val(vertices) as isize,
                vertices.as_ptr().cast(),
                gl::STATIC_DRAW,
            );
            for (index, components, offset) in [
                (0, 3, offset_of!(Vertex, position)),
                (1, 3, offset_of!(Vertex, normal)),
                (2, 2, offset_of!(Vertex, uv)),
            ] {
                gl::VertexAttribPointer(
                    index,
                    components,
                    gl::FLOAT,
                    gl::FALSE,
                    size_of::<Vertex>() as i32,
                    offset as *const _,
                );
                gl::EnableVertexAttribArray(index);
            }
        }
        Ok(mesh)
    }

    pub fn set_wireframe(&self, enabled: bool) {
        let mode = if enabled { gl::LINE } else { gl::FILL };
        unsafe { gl::PolygonMode(gl::FRONT_AND_BACK, mode) }
    }

    pub fn begin_frame(&self, width: i32, height: i32) {
        unsafe {
            gl::Viewport(0, 0, width, height);
            gl::ClearColor(0.1, 0.1, 0.1, 1.);
            gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);
        }
    }

    pub fn draw(&self, shader: &Shader, model: &Mat4) {
        shader.use_program();
        shader.set_matrix(c"model", model);
        unsafe {
            gl::BindVertexArray(self.vao);
            gl::DrawArrays(gl::TRIANGLES, 0, self.count);
        }
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        unsafe {
            gl::UseProgram(0);
            gl::DeleteVertexArrays(1, &self.vao);
            gl::DeleteBuffers(1, &self.vbo);
        }
    }
}

pub struct Texture(u32);

impl Texture {
    pub fn load(path: &str) -> Result<Self, String> {
        let pixels = image::open(path)
            .map_err(|e| format!("{path}: {e}"))?
            .into_rgba8();
        let mut texture = Self(0);
        unsafe {
            gl::GenTextures(1, &mut texture.0);
            gl::BindTexture(gl::TEXTURE_2D, texture.0);
            gl::TexParameteri(
                gl::TEXTURE_2D,
                gl::TEXTURE_MIN_FILTER,
                gl::LINEAR_MIPMAP_LINEAR as i32,
            );
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, gl::LINEAR as i32);
            gl::TexImage2D(
                gl::TEXTURE_2D,
                0,
                gl::RGBA as i32,
                pixels.width() as i32,
                pixels.height() as i32,
                0,
                gl::RGBA,
                gl::UNSIGNED_BYTE,
                pixels.as_ptr().cast(),
            );
            gl::GenerateMipmap(gl::TEXTURE_2D);
        }
        Ok(texture)
    }

    pub fn bind(&self, unit: u32) {
        unsafe {
            gl::ActiveTexture(gl::TEXTURE0 + unit);
            gl::BindTexture(gl::TEXTURE_2D, self.0);
        }
    }
}

impl Drop for Texture {
    fn drop(&mut self) {
        unsafe { gl::DeleteTextures(1, &self.0) }
    }
}
