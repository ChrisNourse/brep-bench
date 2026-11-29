//! A drum: the cylinder of radius 8 on the z axis from z = 0 to z = 6, with a thin flange around
//! its side, a ring from radius 8 out to radius 11 and from z = 2.2 to z = 3.8, 1.6 thick. Shrink
//! it by 1: the solid of every point at least 1 from the flanged drum's outside.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    let grown = |solid: &Solid, d: f64| done(thickened(solid, d, None, false));
    let drum = rod(s, 2, [0.0, 0.0], 0.0, 6.0, 8.0, 0.0)?;
    let flange = rod(s, 2, [0.0, 0.0], 2.2, 3.8, 11.0, 0.0)?;
    grown(&apply(Op::Union, &drum, &flange)?, -1.0)
}
