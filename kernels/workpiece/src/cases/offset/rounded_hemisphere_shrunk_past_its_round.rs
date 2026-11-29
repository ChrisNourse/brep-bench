//! The half of the ball of radius 5 about the origin above the plane z = 0, with its rim, where the
//! flat meets the ball, rounded to radius 1: the round is a piece of a torus whose tube has radius
//! 1 about the circle of radius √15 at z = 1, tangent to the flat along the circle of radius √15
//! and to the ball along the circle through (5√15/4, 5/4). Shrink it by 3/2: the solid of every
//! point at least 3/2 from its outside.
use crate::offsets::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let whole = ball(s, [0.0; 3], 5.0, ID)?;
    let below = block(s, [-6.0, -6.0, -6.0], [6.0, 6.0, 0.0])?;
    let half = apply(Op::Cut, &whole, &below)?;
    let rounded = blended(&half, &rim(&half, 5.0, 0.0), &round(1.0), false)?;
    grown(&rounded, -1.5)
}
