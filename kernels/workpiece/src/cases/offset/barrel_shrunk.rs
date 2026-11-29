//! A barrel: the ball of radius 5 centered on the origin, cut by the planes z = −3 and z = 3,
//! keeping the part between them, whose flat ends are disks of radius 4. Shrink it by 1: keep every
//! point of it at least 1 from its boundary.
use crate::offsets::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let whole = ball(s, [0.0; 3], 5.0, ID)?;
    let between = block(s, [-6.0, -6.0, -3.0], [6.0, 6.0, 3.0])?;
    grown(&apply(Op::Intersect, &whole, &between)?, -1.0)
}
