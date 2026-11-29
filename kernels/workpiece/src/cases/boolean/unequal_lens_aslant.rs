//! Two balls: one of radius 5.511 centered on the origin, and one of radius 3.317 centered at
//! (4.231, 3.467, 2.653), about 6.08 from it, so that they overlap but neither holds the other.
//! Make the lens common to both.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = ball(s, [0.0; 3], 5.511, ID)?;
    let b = ball(s, [4.231, 3.467, 2.653], 3.317, ID)?;
    apply(Op::Intersect, &a, &b)
}
