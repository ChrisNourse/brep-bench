//! A block from (−10, −10, −10) to (10, 10, 0). Cut from it a ball of radius 5 centered on the
//! origin, leaving a hemispherical pocket in its top face.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = block(s, [-10.0, -10.0, -10.0], [10.0, 10.0, 0.0])?;
    let b = ball(s, [0.0; 3], 5.0, ID)?;
    apply(Op::Cut, &a, &b)
}
