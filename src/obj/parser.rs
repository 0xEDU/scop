use super::{Model, ObjError};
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_independent_attributes_and_ignores_metadata() {
        let data = b" # comment\r\n\t\r\no model\nmtllib missing.mtl\n v\t1 2 -3 1#xyz\r\nvt 0.5\nvt 1 2 3\nvn 0 1 0\n";
        let model = parse(&data[..]).unwrap();
        assert_eq!(model.positions, [Vec3::new(1., 2., -3.)]);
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
}
