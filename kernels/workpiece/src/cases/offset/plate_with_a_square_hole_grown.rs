//! A square plate from (0, 0, 0) to (10, 10, 2) with a square hole through it, the square from (3,
//! 3) to (7, 7), its sides parallel to the plate's. Grow it by 1: the solid of every point within 1
//! of the plate.
use crate::offsets::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let plate = block(s, [0.0; 3], [10.0, 10.0, 2.0])?;
    let hole = block(s, [3.0, 3.0, -1.0], [7.0, 7.0, 3.0])?;
    grown(&apply(Op::Cut, &plate, &hole)?, 1.0)
}
