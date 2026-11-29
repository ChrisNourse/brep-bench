//! A drum: the cylinder of radius 10 on the z axis from z = 0 to z = 10, with a groove around its
//! side from z = 4.2 to z = 5.8, 1.6 wide, cut 3 deep (to radius 7). Grow it by 1: the solid of
//! every point within 1 of the grooved drum.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    let grown = |solid: &Solid, d: f64| done(thickened(solid, d, None, false));
    let drum = rod(s, 2, [0.0, 0.0], 0.0, 10.0, 10.0, 0.0)?;
    let wide = rod(s, 2, [0.0, 0.0], 4.2, 5.8, 12.0, 0.0)?;
    let core = rod(s, 2, [0.0, 0.0], 3.0, 7.0, 7.0, 0.0)?;
    let groove = apply(Op::Cut, &wide, &core)?;
    grown(&apply(Op::Cut, &drum, &groove)?, 1.0)
}
