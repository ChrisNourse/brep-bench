//! A ball of radius 10 centered on the origin, and a solid cylinder of radius 5 whose axis is the
//! line x = 5, y = 0, parallel to the z axis, running from z = −12 to z = 12. Make the solid common
//! to both.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = ball(s, [0.0; 3], 10.0, ID)?;
    let b = rod(s, 2, [5.0, 0.0], -12.0, 12.0, 5.0, 0.0)?;
    let op = Op::Intersect;
    apply(op, &a, &b)
}
