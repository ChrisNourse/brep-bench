//! A ball of radius 20 centered on the origin, with a round hole of radius 6 bored right through it
//! parallel to the y axis. The hole's axis is the line x = 5, z = 0, so the hole runs from x = −1
//! to x = 11 and stays inside the ball's outline: it enters and leaves through the sphere and never
//! breaks out of its side. If you cut the hole with a cylinder, make it run past the ball at both
//! ends.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = ball(s, [0.0; 3], 20.0, ID)?;
    let b = rod(s, 1, [5.0, 0.0], -25.0, 25.0, 6.0, 0.0)?;
    apply(Op::Cut, &a, &b)
}
