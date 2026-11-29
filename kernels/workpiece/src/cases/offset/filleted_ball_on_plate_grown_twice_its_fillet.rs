//! A plate, the cylinder of radius 8 about the z axis from z = −2 to z = 0, and on it the ball of
//! radius 3 about (0, 0, 1), joined: the ball stands up out of the plate's top through the circle
//! of radius √8. The concave edge where the ball meets the plate's top is filleted to radius 1.5: a
//! piece of a torus tangent to the top and to the ball. Grow the solid by 3 with rounded edges:
//! every point within 3 of it.
use crate::offsets::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let plate = rod(s, 2, [0.0, 0.0], -2.0, 0.0, 8.0, 0.0)?;
    let top = ball(s, [0.0, 0.0, 1.0], 3.0, ID)?;
    let joined = apply(Op::Union, &plate, &top)?;
    let filleted = blended(&joined, &rim(&joined, 8f64.sqrt(), 0.0), &round(1.5), false)?;
    grown(&filleted, 3.0)
}
