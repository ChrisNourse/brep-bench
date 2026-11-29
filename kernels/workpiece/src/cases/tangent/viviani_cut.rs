//! A ball of radius 10 centered on the origin, bored by a solid cylinder of radius 5 whose axis is
//! the line x = 5, y = 0, parallel to the z axis, running from z = −12 to z = 12. Cut the cylinder
//! from the ball.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = ball(s, [0.0; 3], 10.0, ID)?;
    let b = rod(s, 2, [5.0, 0.0], -12.0, 12.0, 5.0, 0.0)?;
    let op = Op::Cut;
    apply(op, &a, &b)
}
