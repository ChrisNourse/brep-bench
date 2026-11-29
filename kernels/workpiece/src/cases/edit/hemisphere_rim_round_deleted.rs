//! The half of the ball of radius 5 about the origin above the plane z = 0, with its rim, where the
//! flat meets the ball, rounded to radius 1: the round is a piece of a torus whose tube has radius 1
//! about the circle of radius √15 at z = 1, tangent to the flat and to the ball.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let whole = ball(s, [0.0; 3], 5.0, ID)?;
    let below = block(s, [-6.0, -6.0, -6.0], [6.0, 6.0, 0.0])?;
    let half = apply(Op::Cut, &whole, &below)?;
    let rim = pick(&half, |_, m, _| near(m.z, 0.0));
    let rounded = blended(&half, &rim, &round(1.0), true)?;
    let fillet = faces_at(&rounded, |p| on_tube(p, 15f64.sqrt(), 1.0, 1.0));
    deleted(&rounded, &fillet)
}
