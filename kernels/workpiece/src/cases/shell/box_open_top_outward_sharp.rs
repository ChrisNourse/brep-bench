//! The box from the origin to (10, 8, 6), shelled outward to a wall 1 thick, open at its top face,
//! z = 6, with its edges kept sharp. The box's faces other than the top become the inside of the
//! wall; the outside is each of them moved 1 outward along its normal, the moved faces extended
//! until they meet, and cut off by the plane of the top, z = 6, which is the rim.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    let level = |z: f64| move |p: Point3| near(p.z, z);
    let box_ = |s: &mut Scene| block(s, [0.0; 3], [10.0, 8.0, 6.0]);
    let solid = box_(s)?;
    let top = faces_at(&solid, level(6.0));
    done(thickened(&solid, 1.0, Some(&top), true))
}
