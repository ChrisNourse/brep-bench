//! A ball of radius 5 centered on the origin, united with a cylinder of the same radius on the z
//! axis, from z = −3 to z = 3.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = ball(s, [0.0; 3], 5.0, ID)?;
    let b = rod(s, 2, [0.0, 0.0], -3.0, 3.0, 5.0, 0.0)?;
    apply(Op::Union, &a, &b)
}
