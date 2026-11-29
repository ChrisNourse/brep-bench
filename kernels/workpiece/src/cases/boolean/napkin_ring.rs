//! A ball of radius 5 centered on the origin, with a hole of radius 3 bored right through it along
//! the z axis.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = ball(s, [0.0; 3], 5.0, ID)?;
    let b = rod(s, 2, [0.0, 0.0], -6.0, 6.0, 3.0, 0.0)?;
    apply(Op::Cut, &a, &b)
}
