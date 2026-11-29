//! The block from (−10, −10, 0) to (10, 10, 10) with a blind bore of radius 3 down its z axis from
//! the top, 8 deep, to a flat floor at z = 2. Grow it by 4, more than the bore's radius: the solid
//! of every point within 4 of the block.
use crate::offsets::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let whole = block(s, [-10.0, -10.0, 0.0], [10.0, 10.0, 10.0])?;
    let bore = rod(s, 2, [0.0, 0.0], 2.0, 11.0, 3.0, 0.0)?;
    grown(&apply(Op::Cut, &whole, &bore)?, 4.0)
}
