use crate::geometry::{Vec3, Vertex};

fn face(corners: [Vec3; 4], normal: Vec3, uv: [[f32; 2]; 4]) -> [Vertex; 6] {
    [0, 1, 2, 2, 3, 0].map(|i| Vertex::new(corners[i], normal, uv[i]))
}

pub(super) fn vertices() -> [Vertex; 36] {
    let a = Vec3::new(-0.5, -0.5, -0.5);
    let b = Vec3::new(0.5, -0.5, -0.5);
    let c = Vec3::new(0.5, 0.5, -0.5);
    let d = Vec3::new(-0.5, 0.5, -0.5);
    let e = Vec3::new(-0.5, -0.5, 0.5);
    let f = Vec3::new(0.5, -0.5, 0.5);
    let g = Vec3::new(0.5, 0.5, 0.5);
    let h = Vec3::new(-0.5, 0.5, 0.5);

    let front = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]];
    let side = [[1., 0.], [1., 1.], [0., 1.], [0., 0.]];
    let top = [[0., 1.], [1., 1.], [1., 0.], [0., 0.]];
    let faces = [
        face([a, b, c, d], Vec3::new(0., 0., -1.), front),
        face([e, f, g, h], Vec3::new(0., 0., 1.), front),
        face([h, d, a, e], Vec3::new(-1., 0., 0.), side),
        face([g, c, b, f], Vec3::new(1., 0., 0.), side),
        face([a, b, f, e], Vec3::new(0., -1., 0.), top),
        face([d, c, g, h], Vec3::new(0., 1., 0.), top),
    ];
    std::array::from_fn(|i| faces[i / 6][i % 6])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn six_faces_cover_unit_cube() {
        let cube = vertices();
        assert_eq!(cube.len(), 36);
        for (i, face) in cube.as_chunks::<6>().0.iter().enumerate() {
            let normal = face[0].normal;
            assert_eq!(normal.length(), 1.);
            assert!(cube[..i * 6].iter().all(|v| v.normal != normal));
            for v in face {
                let p = v.position;
                assert_eq!(v.normal, normal);
                assert_eq!(p.dot(normal), 0.5);
                assert!([p.x, p.y, p.z].iter().all(|x| x.abs() == 0.5));
                assert!(v.uv.iter().all(|x| (0.0..=1.0).contains(x)));
            }
            for tri in face.as_chunks::<3>().0 {
                let a = tri[1].position - tri[0].position;
                let b = tri[2].position - tri[0].position;
                assert_eq!(a.cross(b).length(), 1.);
            }
        }
    }
}
