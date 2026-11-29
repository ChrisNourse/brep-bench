//! The box from the origin to (10, 8, 6), shelled outward to a wall 1 thick, open at its top face,
//! z = 6. The box's faces other than the top become the inside of the wall, and the wall is every
//! point outside the box within 1 of those faces, up to the plane of the top, z = 6, which is the
//! rim. So the outside of the wall is each face moved 1 outward, joined at the box's convex edges
//! by a quarter cylinder of radius 1 about the edge, and at the bottom corners by an eighth of a
//! ball of radius 1 about the corner.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    let level = |z: f64| move |p: Point3| near(p.z, z);
    let box_ = |s: &mut Scene| block(s, [0.0; 3], [10.0, 8.0, 6.0]);
    let solid = box_(s)?;
    let top = faces_at(&solid, level(6.0));
    done(thickened(&solid, 1.0, Some(&top), false))
}
