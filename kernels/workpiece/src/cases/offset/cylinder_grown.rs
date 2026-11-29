//! A cylinder of radius 5 on the z axis, from z = 0 to z = 10, grown by 1: the solid of every point
//! within 1 of the cylinder.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    let grown = |solid: &Solid, d: f64| done(thickened(solid, d, None, false));
    grown(&rod(s, 2, [0.0, 0.0], 0.0, 10.0, 5.0, 0.0)?, 1.0)
}
