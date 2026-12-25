use super::{FaceVertex, Model, ObjError};
use crate::geometry::Vec3;
use std::io::BufRead;

pub(super) fn parse(reader: impl BufRead) -> Result<Model, ObjError> {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_independent_attributes_and_ignores_metadata() {
        let data = b" # comment\r\n\t\r\no model\nmtllib missing.mtl\n v\t1 2 -3 1#xyz\r\nvt 0.5\nvt 1 2 3\nvn 0 1 0\nv 0 0 0\nv 1 0 0\nf 1 2 3\n";
        let model = parse(&data[..]).unwrap();
        assert_eq!(model.positions[0], Vec3::new(1., 2., -3.));
        assert_eq!(model.tex_coords, [[0.5, 0.], [1., 2.]]);
        assert_eq!(model.normals, [Vec3::new(0., 1., 0.)]);
    }

    #[test]
    fn rejects_invalid_attributes_with_physical_line_numbers() {
        for record in [
            "v 1 2",
            "vt",
            "vn 1 2 3 4",
            "v NaN 1 2",
            "vt inf",
            "vn 0 x 0",
            "v 1 2 3 bad",
        ] {
            let input = format!("# header\n\n{record}");
            assert!(
                matches!(
                    parse(input.as_bytes()),
                    Err(ObjError::Record { line: 3, .. })
                ),
                "{record}"
            );
        }
    }

    const ATTRIBUTES: &str = "v 0 0 0\nv 1 0 0\nv 0 1 0\nvt 0 0\nvt 1 0\nvn 0 0 1\n";

    #[test]
    fn resolves_each_index_against_its_own_array_at_the_face() {
        let input = format!(
            "{ATTRIBUTES}f 1 2/1 3//1\nf -3/-2/-1 -2/-1/-1 -1/1/1\nv 0 0 1\nvt 1 1\nvn 1 0 0"
        );
        let model = parse(input.as_bytes()).unwrap();
        let vertex = |position, tex_coord, normal| FaceVertex {
            position,
            tex_coord,
            normal,
        };
        assert_eq!(
            model.triangles[0],
            [
                vertex(0, None, None),
                vertex(1, Some(0), None),
                vertex(2, None, Some(0))
            ]
        );
        assert_eq!(
            model.triangles[1],
            [
                vertex(0, Some(0), Some(0)),
                vertex(1, Some(1), Some(0)),
                vertex(2, Some(0), Some(0))
            ]
        );
    }

    #[test]
    fn rejects_invalid_references() {
        for field in [
            "0",
            "4",
            "-4",
            "1/3",
            "1//-2",
            "1/0",
            "1//0",
            "1/",
            "1//",
            "1/1/",
            "/1/1",
            "1/2/1/1",
            "abc",
            "999999999999999999999",
            "-9223372036854775808",
        ] {
            let input = format!("{ATTRIBUTES}f 1 2 {field}");
            assert!(
                matches!(
                    parse(input.as_bytes()),
                    Err(ObjError::Record { line: 7, .. })
                ),
                "{field}"
            );
        }
    }

    #[test]
    fn triangulates_convex_faces_in_source_order() {
        let input = format!("{ATTRIBUTES}v 1 1 0\nv 0.5 2 0\nf 1 3 4 2\nf 1/1/1 2 4 5/2/1 3");
        let model = parse(input.as_bytes()).unwrap();
        assert_eq!(model.face_count, 2);
        let indices: Vec<_> = model
            .triangles
            .iter()
            .map(|t| t.map(|v| v.position))
            .collect();
        assert_eq!(
            indices,
            [[0, 2, 3], [0, 3, 1], [0, 1, 3], [0, 3, 4], [0, 4, 2]]
        );
        assert_eq!(model.triangles[2][0], model.triangles[4][0]);
        assert_eq!(model.triangles[3][2], model.triangles[4][1]);
        assert_eq!(model.triangles[4][1].tex_coord, Some(1));
        assert_eq!(model.triangles[4][1].normal, Some(0));
    }

    #[test]
    fn requires_faces_with_at_least_three_vertices() {
        for data in ["", "# comment", ATTRIBUTES] {
            assert!(matches!(parse(data.as_bytes()), Err(ObjError::NoFaces)));
        }
        for face in ["f", "f 1", "f 1 2"] {
            let input = format!("{ATTRIBUTES}{face}");
            assert!(matches!(
                parse(input.as_bytes()),
                Err(ObjError::Record { line: 7, .. })
            ));
        }
    }
}
