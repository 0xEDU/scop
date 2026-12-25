use super::{load, obj::parse, FaceVertex, ObjError};
use crate::geometry::Vec3;
use std::path::Path;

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
    let input =
        format!("{ATTRIBUTES}f 1 2/1 3//1\nf -3/-2/-1 -2/-1/-1 -1/1/1\nv 0 0 1\nvt 1 1\nvn 1 0 0");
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
