//! The plate of `offset/drilled-plate-grown`, from (−10, −10, 0) to (10, 10, 4), with a round
//! recess of radius 3 sunk 1 into its top about the z axis (a flat floor at z = 3), grown by 4,
//! more than the recess's radius: the solid of every point within 4 of the plate.
use crate::offsets::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let plate = block(s, [-10.0, -10.0, 0.0], [10.0, 10.0, 4.0])?;
    let recess = rod(s, 2, [0.0, 0.0], 3.0, 5.0, 3.0, 0.0)?;
    grown(&apply(Op::Cut, &plate, &recess)?, 4.0)
}
