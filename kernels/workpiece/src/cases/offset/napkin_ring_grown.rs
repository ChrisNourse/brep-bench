//! A napkin ring: a ball of radius 5 centered on the origin, with a hole of radius 3 bored right
//! through it along the z axis. Grow it by 1: the solid of every point within 1 of the ring.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    let grown = |solid: &Solid, d: f64| done(thickened(solid, d, None, false));
    let whole = ball(s, [0.0; 3], 5.0, ID)?;
    let bore = rod(s, 2, [0.0, 0.0], -6.0, 6.0, 3.0, 0.0)?;
    grown(&apply(Op::Cut, &whole, &bore)?, 1.0)
}
