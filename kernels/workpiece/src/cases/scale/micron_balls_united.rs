//! Two balls united, a thousand times smaller than `scale/balls-united-a-million-from-the-origin`
//! and at the origin: a ball of radius 0.005 centered on the origin, and a ball of radius 0.004
//! centered on (0.002, 0.003, 0.006), 0.007 from the first.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = ball(s, [0.0; 3], 0.005, ID)?;
    let b = ball(s, [0.002, 0.003, 0.006], 0.004, ID)?;
    apply(Op::Union, &a, &b)
}
