//! A plate, the cylinder of radius 8 about the z axis from z = −2 to z = 0, and on it a boss, the
//! cone frustum from radius 4 at z = 0 to radius 1 at z = 6, joined. The concave edge where the
//! boss's cone meets the plate's top is filleted to radius 1.5: a piece of a torus tangent to the
//! top and to the cone. Grow the solid by 3 with rounded edges: every point within 3 of it.
use crate::offsets::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let plate = rod(s, 2, [0.0, 0.0], -2.0, 0.0, 8.0, 0.0)?;
    let boss = turned_z(s, &[[0.0, 0.0], [4.0, 0.0], [1.0, 6.0], [0.0, 6.0]])?;
    let joined = apply(Op::Union, &plate, &boss)?;
    let filleted = blended(&joined, &rim(&joined, 4.0, 0.0), &round(1.5), false)?;
    grown(&filleted, 3.0)
}
