mod error;
mod model;
#[cfg(test)]
mod tests;

use crate::geometry::Vec3;
pub use error::ObjError;
pub use model::{FaceVertex, Model};
use std::{
    fs::File,
    io::{BufRead, BufReader},
    path::Path,
};

pub fn load(path: &Path) -> Result<Model, ObjError> {
    let file = File::open(path).map_err(ObjError::Io)?;
    parse(BufReader::new(file))
}

fn parse(reader: impl BufRead) -> Result<Model, ObjError> {
    let mut model = Model::default();
    for (i, line) in reader.lines().enumerate() {
        let line = line.map_err(ObjError::Io)?;
        let record = line
            .split_once('#')
            .map_or(line.as_str(), |(before, _)| before);
        parse_record(&mut model, record).map_err(|reason| ObjError::Record {
            line: i + 1,
            reason,
        })?;
    }
    if model.face_count == 0 {
        return Err(ObjError::NoFaces);
    }
    Ok(model)
}

fn parse_record(model: &mut Model, record: &str) -> Result<(), String> {
    let mut fields = record.split_whitespace();
    match fields.next() {
        Some("v") => {
            let [x, y, z, _] = components("v", fields, 3)?;
            model.positions.push(Vec3::new(x, y, z));
        }
        Some("vt") => {
            let [u, v, _] = components("vt", fields, 1)?;
            model.tex_coords.push([u, v]);
        }
        Some("vn") => {
            let [x, y, z] = components("vn", fields, 3)?;
            model.normals.push(Vec3::new(x, y, z));
        }
        Some("f") => {
            let face = fields
                .map(|field| face_vertex(model, field))
                .collect::<Result<Vec<_>, _>>()?;
            if face.len() < 3 {
                return Err("face requires at least 3 vertices".into());
            }
            // Fan triangulation preserves the winding of convex faces.
            for edge in face[1..].windows(2) {
                model.triangles.push([face[0], edge[0], edge[1]]);
            }
            model.face_count += 1;
        }
        _ => {}
    }
    Ok(())
}

fn components<'a, const N: usize>(
    kind: &str,
    fields: impl Iterator<Item = &'a str>,
    minimum: usize,
) -> Result<[f32; N], String> {
    let mut values = [0.; N];
    let mut count = 0;
    for field in fields {
        if count == N {
            return Err(format!("{kind} accepts at most {N} components"));
        }
        values[count] = field
            .parse::<f32>()
            .ok()
            .filter(|v| v.is_finite())
            .ok_or_else(|| format!("invalid {kind} component '{field}'"))?;
        count += 1;
    }
    if count < minimum {
        return Err(format!("{kind} requires at least {minimum} components"));
    }
    Ok(values)
}

fn face_vertex(model: &Model, field: &str) -> Result<FaceVertex, String> {
    let mut parts = field.split('/');
    let (position, uv, normal) = match (parts.next(), parts.next(), parts.next(), parts.next()) {
        (Some(p), None, None, None) => (p, None, None),
        (Some(p), Some(t), None, None) => (p, Some(t), None),
        (Some(p), Some(""), Some(n), None) => (p, None, Some(n)),
        (Some(p), Some(t), Some(n), None) => (p, Some(t), Some(n)),
        _ => return Err(format!("invalid face reference '{field}'")),
    };
    Ok(FaceVertex {
        position: index(position, model.positions.len(), "position")?,
        tex_coord: uv
            .map(|t| index(t, model.tex_coords.len(), "texture"))
            .transpose()?,
        normal: normal
            .map(|n| index(n, model.normals.len(), "normal"))
            .transpose()?,
    })
}

fn index(field: &str, len: usize, kind: &str) -> Result<usize, String> {
    let value = field
        .parse::<isize>()
        .map_err(|_| format!("invalid {kind} index '{field}'"))?;
    let resolved = if value < 0 {
        len.checked_sub(value.unsigned_abs())
    } else {
        (value as usize).checked_sub(1)
    };
    resolved
        .filter(|&i| i < len)
        .ok_or_else(|| format!("{kind} index {value} out of bounds ({len} available)"))
}
