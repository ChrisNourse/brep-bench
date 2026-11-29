//! The box from the origin to (10, 8, 6), hollowed to a wall 1 thick with no opening: every face
//! stays as the outside, and each is moved 1 inward along its normal to make the inside. The cavity
//! is closed: the result is the box less the box from (1, 1, 1) to (9, 7, 5), one solid bounded by
//! two shells, the outer one facing out and the cavity's facing in, toward the void.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    // A shell inward, open at the faces where `open` says.
    let shell = |solid: &Solid, t: f64, open: &dyn Fn(Point3) -> bool| {
        let faces = faces_at(solid, open);
        done(thickened(solid, -t, Some(&faces), false))
    };
    let nowhere = |_: Point3| false;
    let box_ = |s: &mut Scene| block(s, [0.0; 3], [10.0, 8.0, 6.0]);
    shell(&box_(s)?, 1.0, &nowhere)
}
