use crate::{geometry::Vec3, parser::Model};

pub(super) struct Bounds {
    center: Vec3,
    radius: f32,
}

impl Bounds {
    pub(super) fn from_model(model: &Model) -> Result<Self, String> {
        let positions = model
            .triangles
            .iter()
            .flatten()
            .map(|v| model.positions[v.position]);
        let mut min = Vec3::new(f32::INFINITY, f32::INFINITY, f32::INFINITY);
        let mut max = min * -1.;
        for p in positions.clone() {
            if !p.x.is_finite() || !p.y.is_finite() || !p.z.is_finite() {
                return Err("non-finite position".into());
            }
            min = Vec3::new(min.x.min(p.x), min.y.min(p.y), min.z.min(p.z));
            max = Vec3::new(max.x.max(p.x), max.y.max(p.y), max.z.max(p.z));
        }
        let center = Vec3::new(
            min.x.midpoint(max.x),
            min.y.midpoint(max.y),
            min.z.midpoint(max.z),
        );
        let radius = positions
            .map(|p| {
                let d = p - center;
                d.x.hypot(d.y).hypot(d.z)
            })
            .fold(0., f32::max);
        if !radius.is_finite() || radius == 0. {
            return Err("model has zero or non-finite extent".into());
        }
        Ok(Self { center, radius })
    }

    pub(super) fn normalize(&self, p: Vec3) -> Vec3 {
        (p - self.center) / self.radius
    }
}
