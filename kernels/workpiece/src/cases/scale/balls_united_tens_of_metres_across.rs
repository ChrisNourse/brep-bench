//! Two balls united, ten thousand times larger than `scale/balls-united-a-million-from-the-origin`
//! and at the origin: a ball of radius 50000 centered on the origin, and a ball of radius 40000
//! centered on (20000, 30000, 60000), 70000 from the first.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = ball(s, [0.0; 3], 50000.0, ID)?;
    let b = ball(s, [20000.0, 30000.0, 60000.0], 40000.0, ID)?;
    apply(Op::Union, &a, &b)
}
