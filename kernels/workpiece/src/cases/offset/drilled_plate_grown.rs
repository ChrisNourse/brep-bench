//! The plate from (−10, −10, 0) to (10, 10, 4), with a hole of radius 3 drilled through it along
//! the z axis. Grow it by 1: the solid of every point within 1 of the drilled plate.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    let grown = |solid: &Solid, d: f64| done(thickened(solid, d, None, false));
    let plate = block(s, [-10.0, -10.0, 0.0], [10.0, 10.0, 4.0])?;
    let hole = rod(s, 2, [0.0, 0.0], -1.0, 5.0, 3.0, 0.0)?;
    grown(&apply(Op::Cut, &plate, &hole)?, 1.0)
}
