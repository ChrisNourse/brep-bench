//! The box from the origin to (10, 8, 6). Shell it inward to a wall 1 thick, open at two faces that
//! share an edge, its top, z = 6, and its front, y = 0. The outside of the wall is the box's other
//! four faces, unmoved, and the inside is each of them moved 1 inward along its normal, onto the
//! surface offset 1 from it. The moved faces are extended or trimmed where they meet one another,
//! and run on until they meet the surface of an opening, which is left as a rim between the outside
//! and the inside.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    let level = |z: f64| move |p: Point3| near(p.z, z);
    let box_ = |s: &mut Scene| block(s, [0.0; 3], [10.0, 8.0, 6.0]);
    let solid = box_(s)?;
    let mut open = faces_at(&solid, level(6.0));
    open.extend(faces_at(&solid, |p| near(p.y, 0.0)));
    done(thickened(&solid, -1.0, Some(&open), false))
}
