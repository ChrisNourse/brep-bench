//! Two balls of radius 5, one centered on the origin and one at (6, 0, 0). Make their union.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = ball(s, [0.0; 3], 5.0, ID)?;
    let b = ball(s, [6.0, 0.0, 0.0], 5.0, ID)?;
    apply(
        Op::Union,
        &a,
        &b,
    )
}
