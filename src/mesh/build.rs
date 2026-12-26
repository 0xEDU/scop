use super::bounds::Bounds;
use crate::{
    geometry::{Vec3, Vertex},
    parser::Model,
};

fn unit(v: Vec3) -> Option<Vec3> {
    let length = v.x.hypot(v.y).hypot(v.z);
    (length > 0. && length.is_finite()).then(|| v / length)
}

/// Expand the parser's validated corner indices into a centered triangle list.
pub fn build(model: &Model) -> Result<Vec<Vertex>, String> {
    let bounds = Bounds::from_model(model)?;
    let mut vertices = Vec::with_capacity(model.triangles.len() * 3);
    for triangle in &model.triangles {
        let positions = triangle.map(|v| bounds.normalize(model.positions[v.position]));
        let [a, b, c] = positions;
        let Some(face_normal) = unit((b - a).cross(c - a)) else {
            continue;
        };
        for (corner, position) in triangle.iter().zip(positions) {
            let normal = corner
                .normal
                .and_then(|i| unit(model.normals[i]))
                .unwrap_or(face_normal);
            let uv = corner.tex_coord.map_or([0.; 2], |i| model.tex_coords[i]);
            vertices.push(Vertex::new(position, normal, uv));
        }
    }
    if vertices.is_empty() {
        return Err("model contains no non-degenerate triangles".into());
    }
    Ok(vertices)
}
