//! Two balls of radius 5, one centered on the origin and one at (9.999999, 0, 0), so that they
//! overlap to a depth of only 10⁻⁶. Make the lens common to both.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = ball(s, [0.0; 3], 5.0, ID)?;
    let b = ball(s, [9.999_999, 0.0, 0.0], 5.0, ID)?;
    apply(Op::Intersect, &a, &b)
}
