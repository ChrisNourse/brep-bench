//! The plate of `offset/drilled-plate-grown`, from (−10, −10, 0) to (10, 10, 4) with a hole of
//! radius 3 drilled through it along the z axis, grown by 4, more than the hole's radius: the solid
//! of every point within 4 of the drilled plate.
use crate::offsets::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let plate = block(s, [-10.0, -10.0, 0.0], [10.0, 10.0, 4.0])?;
    let hole = rod(s, 2, [0.0, 0.0], -1.0, 5.0, 3.0, 0.0)?;
    grown(&apply(Op::Cut, &plate, &hole)?, 4.0)
}
