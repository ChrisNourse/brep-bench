//! A plate, the disk of radius 8 about the z axis from z = −2 to z = 0, and on it the ball of radius
//! 3 about (0, 0, 1), joined to it: the ball stands up out of the plate's top through the circle of
//! radius √8 at z = 0. The concave edge where they meet is beveled: the frustum from radius 4 at z =
//! 0 to radius 3 at z = 1 is joined too, so a cone runs from the plate's top at radius 4 up and in to
//! the ball's equator, the circle of radius 3 at z = 1, filling the groove.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let plate = rod(s, 2, [0.0, 0.0], -2.0, 0.0, 8.0, 0.0)?;
    let ball = ball(s, [0.0, 0.0, 1.0], 3.0, ID)?;
    let bevel = frustum(s, (4.0, 0.0), (3.0, 1.0), 0.0)?;
    let both = apply(Op::Union, &plate, &ball)?;
    let beveled = apply(Op::Union, &both, &bevel)?;
    let cone = faces_at(&beveled, |p| {
        on_cone(p, (4.0, 0.0), (3.0, 1.0)) && p.z > -1e-6 && p.z < 1.0 + 1e-6
    });
    deleted(&beveled, &cone)
}
