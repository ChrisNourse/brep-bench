//! The half of the ball of radius 5 about the origin above the plane z = 0, with its rim, where the
//! flat meets the ball, rounded to radius 1: the round is a piece of a torus whose tube has radius 1
//! about the circle of radius √15 at z = 1, tangent to the flat along the circle of radius √15 and to
//! the ball along the circle through (5√15/4, 5/4). Hollow it to walls 2 thick: keep every point
//! within 2 of its outside, leaving a closed cavity, every point at least 2 inside it.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let whole = ball(s, [0.0; 3], 5.0, ID)?;
    let below = block(s, [-6.0, -6.0, -6.0], [6.0, 6.0, 0.0])?;
    let half = apply(Op::Cut, &whole, &below)?;
    let rim = pick(&half, |_, m, _| near(m.z, 0.0));
    hollowed(&blended(&half, &rim, &round(1.0), true)?, 2.0)
}
