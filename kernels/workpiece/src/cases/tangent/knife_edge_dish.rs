//! A cylinder of radius 5 on the z axis, from z = 0 to z = 10. Cut from it a ball of radius 5
//! centered at (0, 0, 10), the middle of its top face.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = rod(s, 2, [0.0, 0.0], 0.0, 10.0, 5.0, 0.0)?;
    let b = ball(s, [0.0, 0.0, 10.0], 5.0, ID)?;
    apply(Op::Cut, &a, &b)
}
