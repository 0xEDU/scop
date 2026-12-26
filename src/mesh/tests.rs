use super::bounds::Bounds;
use super::build;
use crate::{
    geometry::Vec3,
    parser::{FaceVertex, Model},
};

fn triangle() -> Model {
    Model {
        positions: vec![
            Vec3::new(-1., 2., 7.),
            Vec3::new(5., 2., 7.),
            Vec3::new(0., 10., 7.),
            Vec3::new(999., 999., 999.),
        ],
        triangles: vec![[0, 1, 2].map(|position| FaceVertex {
            position,
            tex_coord: None,
            normal: None,
        })],
        face_count: 1,
        ..Model::default()
    }
}

#[test]
fn centers_referenced_bounds_and_scales_uniformly() {
    let model = triangle();
    let bounds = Bounds::from_model(&model).unwrap();
    assert_eq!(bounds.normalize(Vec3::new(2., 6., 7.)), Vec3::default());
    assert_eq!(
        bounds.normalize(model.positions[0]),
        Vec3::new(-0.6, -0.8, 0.)
    );
    assert_eq!(
        bounds.normalize(model.positions[2]),
        Vec3::new(-0.4, 0.8, 0.)
    );
}

#[test]
fn rejects_missing_or_invalid_extents() {
    assert!(Bounds::from_model(&Model::default()).is_err());
    let mut model = triangle();
    model.positions.fill(Vec3::default());
    assert!(Bounds::from_model(&model).is_err());
    model.positions[1].y = f32::NAN;
    assert!(Bounds::from_model(&model).is_err());
}

#[test]
fn preserves_corner_attributes_and_generates_missing_normals() {
    let mut model = triangle();
    model.normals = vec![Vec3::default(), Vec3::new(0., -2., 0.)];
    model.tex_coords = vec![[0.1, 0.2], [0.5, 0.9]];
    model.triangles[0][0].normal = Some(1);
    model.triangles[0][1].normal = Some(0);
    model.triangles[0][2].tex_coord = Some(1);
    let vertices = build(&model).unwrap();
    assert_eq!(vertices[0].normal, Vec3::new(0., -1., 0.));
    assert_eq!(vertices[0].uv, [0., 0.]);
    assert_eq!(vertices[1].normal, Vec3::new(0., 0., 1.));
    assert_eq!(vertices[2].normal, vertices[1].normal);
    assert_eq!(vertices[2].uv, [0.5, 0.9]);
    model.triangles[0].swap(0, 1);
    assert_eq!(build(&model).unwrap()[2].normal, Vec3::new(0., 0., -1.));
}

#[test]
fn skips_zero_area_triangles_and_requires_a_drawable_mesh() {
    let mut model = triangle();
    let [a, b, _] = model.triangles[0];
    model.triangles.push([a, b, b]);
    assert_eq!(build(&model).unwrap().len(), 3);
    model.triangles.remove(0);
    assert!(build(&model).is_err());
}

#[test]
fn supplied_models_produce_finite_unit_meshes() {
    for (file, count) in [
        ("42.obj", 228),
        ("teapot.obj", 18960),
        ("teapot2.obj", 18960),
    ] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("resources")
            .join(file);
        let model = crate::parser::load(&path).unwrap();
        let vertices = build(&model).unwrap();
        assert_eq!(vertices.len(), count, "{file}");
        let mut radius = 0_f32;
        for v in vertices {
            let distance = v.position.length();
            assert!(distance.is_finite() && distance <= 1. + 1e-5, "{file}");
            radius = radius.max(distance);
            assert!((v.normal.length() - 1.).abs() < 1e-5, "{file}");
        }
        assert!((radius - 1.).abs() < 1e-5, "{file}");
    }
}
