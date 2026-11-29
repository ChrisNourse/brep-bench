//! The box from the origin to (10, 8, 6). Shell it inward to a wall 0.001 thick, open at its top
//! face, z = 6. The outside of the wall is the box's other five faces, unmoved, and the inside is
//! each of them moved 0.001 inward along its normal, onto the surface offset 0.001 from it. The
//! moved faces are extended or trimmed where they meet one another, and run on until they meet the
//! surface of an opening, which is left as a rim between the outside and the inside.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    // A shell inward, open at the faces where `open` says.
    let shell = |solid: &Solid, t: f64, open: &dyn Fn(Point3) -> bool| {
        let faces = faces_at(solid, open);
        done(thickened(solid, -t, Some(&faces), false))
    };
    let level = |z: f64| move |p: Point3| near(p.z, z);
    let box_ = |s: &mut Scene| block(s, [0.0; 3], [10.0, 8.0, 6.0]);
    shell(&box_(s)?, 0.001, &level(6.0))
}
