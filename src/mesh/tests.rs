use super::bounds::Bounds;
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
