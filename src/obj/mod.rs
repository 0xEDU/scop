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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supplied_models_have_expected_counts_and_valid_indices() {
        for (name, positions, faces, triangles) in [
            ("42.obj", 42, 47, 76),
            ("teapot.obj", 3644, 6320, 6320),
            ("teapot2.obj", 3644, 6320, 6320),
        ] {
            let path = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("resources")
                .join(name);
            let model = load(&path).unwrap();
            assert_eq!(model.positions.len(), positions, "{name}");
            assert_eq!(model.face_count, faces, "{name}");
            assert_eq!(model.triangles.len(), triangles, "{name}");
            assert!(model.tex_coords.is_empty() && model.normals.is_empty());
            for vertex in model.triangles.iter().flatten() {
                assert!(vertex.position < positions, "{name}");
                assert_eq!(vertex.tex_coord, None);
                assert_eq!(vertex.normal, None);
            }
        }
    }
}
