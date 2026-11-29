//! Two balls of radius 5, one centered on the origin and one on (4.8, 0, 3.6). Make their union.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = ball(s, [0.0; 3], 5.0, ID)?;
    let b = ball(s, [4.8, 0.0, 3.6], 5.0, ID)?;
    apply(Op::Union, &a, &b)
}
