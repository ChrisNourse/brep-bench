//! The cube from (−10, −10, −10) to (10, 10, 10) with a closed cavity at its middle, the oblate
//! spheroid of `geometry/oblate-spheroid`, (x² + y²)/36 + z²/9 ≤ 1, taken out of it: a solid
//! bounded by the cube's six faces outside and the spheroid's surface inside, facing into the
//! cavity. Shrink it by 1: keep every point of it at least 1 from its boundary.
use crate::offsets::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let cube = block(s, [-10.0; 3], [10.0; 3])?;
    let cavity = stretched(&ball(s, [0.0; 3], 6.0, ID)?, [1.0, 1.0, 0.5])?;
    grown(&apply(Op::Cut, &cube, &cavity)?, -1.0)
}
