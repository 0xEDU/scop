mod error;
mod parser;

use crate::geometry::Vec3;
pub use error::ObjError;
use std::{fs::File, io::BufReader, path::Path};

#[derive(Debug, Default)]
pub struct Model {
    pub positions: Vec<Vec3>,
    pub tex_coords: Vec<[f32; 2]>,
    pub normals: Vec<Vec3>,
    pub triangles: Vec<[FaceVertex; 3]>,
    pub face_count: usize,
}

/// Zero-based indices into the model's independent attribute arrays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FaceVertex {
    pub position: usize,
    pub tex_coord: Option<usize>,
    pub normal: Option<usize>,
}

pub fn load(path: &Path) -> Result<Model, ObjError> {
    let file = File::open(path).map_err(ObjError::Io)?;
    parser::parse(BufReader::new(file))
}
