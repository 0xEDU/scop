use crate::{matrices::Matrix, tuple::Tuple};
use std::{
    ffi::{CStr, CString},
    fs, ptr,
};

struct Stage(u32);

impl Drop for Stage {
    fn drop(&mut self) {
        unsafe { gl::DeleteShader(self.0) }
    }
}

impl Stage {
    fn compile(path: &str, kind: u32) -> Result<Self, String> {
        let bytes = fs::read(path).map_err(|e| format!("{path}: {e}"))?;
        let source = CString::new(bytes).map_err(|e| format!("{path}: {e}"))?;
        unsafe {
            let stage = Stage(gl::CreateShader(kind));
            gl::ShaderSource(stage.0, 1, &source.as_ptr(), ptr::null());
            gl::CompileShader(stage.0);
            let mut status = 0;
            gl::GetShaderiv(stage.0, gl::COMPILE_STATUS, &mut status);
            if status == 0 {
                let mut size = 0;
                gl::GetShaderiv(stage.0, gl::INFO_LOG_LENGTH, &mut size);
                let mut log = vec![0u8; size as usize];
                gl::GetShaderInfoLog(stage.0, size, ptr::null_mut(), log.as_mut_ptr().cast());
                return Err(format!(
                    "Compiling {path}: {}",
                    String::from_utf8_lossy(&log).trim_end_matches('\0')
                ));
            }
            Ok(stage)
        }
    }
}

pub struct Shader {
    id: u32,
}

impl Drop for Shader {
    fn drop(&mut self) {
        unsafe { gl::DeleteProgram(self.id) }
    }
}

impl Shader {
    pub fn new(vertex_path: &str, fragment_path: &str) -> Result<Self, String> {
        let vertex = Stage::compile(vertex_path, gl::VERTEX_SHADER)?;
        let fragment = Stage::compile(fragment_path, gl::FRAGMENT_SHADER)?;
        unsafe {
            let program = Self {
                id: gl::CreateProgram(),
            };
            gl::AttachShader(program.id, vertex.0);
            gl::AttachShader(program.id, fragment.0);
            gl::LinkProgram(program.id);
            gl::DetachShader(program.id, vertex.0);
            gl::DetachShader(program.id, fragment.0);
            let mut status = 0;
            gl::GetProgramiv(program.id, gl::LINK_STATUS, &mut status);
            if status == 0 {
                let mut size = 0;
                gl::GetProgramiv(program.id, gl::INFO_LOG_LENGTH, &mut size);
                let mut log = vec![0u8; size as usize];
                gl::GetProgramInfoLog(program.id, size, ptr::null_mut(), log.as_mut_ptr().cast());
                return Err(format!(
                    "Linking {vertex_path} and {fragment_path}: {}",
                    String::from_utf8_lossy(&log).trim_end_matches('\0')
                ));
            }
            Ok(program)
        }
    }

    pub fn use_program(&self) {
        unsafe { gl::UseProgram(self.id) }
    }
    pub fn set_int(&self, name: &CStr, value: i32) {
        unsafe {
            gl::Uniform1i(gl::GetUniformLocation(self.id, name.as_ptr()), value);
        }
    }

    pub fn set_float(&self, name: &CStr, value: f32) {
        unsafe {
            gl::Uniform1f(gl::GetUniformLocation(self.id, name.as_ptr()), value);
        }
    }

    pub fn set_matrix(&self, name: &CStr, m: &Matrix) {
        unsafe {
            gl::UniformMatrix4fv(
                gl::GetUniformLocation(self.id, name.as_ptr()),
                1,
                gl::FALSE,
                m.as_ptr(),
            );
        }
    }

    pub fn set_vector(&self, name: &CStr, x: f32, y: f32, z: f32) {
        unsafe {
            gl::Uniform3f(gl::GetUniformLocation(self.id, name.as_ptr()), x, y, z);
        }
    }

    pub fn set_tuple(&self, name: &CStr, t: Tuple) {
        unsafe {
            gl::Uniform3f(
                gl::GetUniformLocation(self.id, name.as_ptr()),
                t.x,
                t.y,
                t.z,
            );
        }
    }
}
