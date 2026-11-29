//! The upper half of the ball of radius 5 centred on the origin: the part with z ≥ 0. Shell it
//! outward to a wall 2.0 thick, open at its dome. The inside of the wall is the half ball's faces other
//! than the opening, unmoved: its flat face, z = 0. The outside is that face moved 2.0 outward along
//! its normal, onto the plane z = −2.0. The moved face is extended until it meets the surface of the
//! opening, the sphere of radius 5, which is left as the rim between the outside and the inside.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let whole = ball(s, [0.0; 3], 5.0, ID)?;
    let below = block(s, [-6.0, -6.0, -6.0], [6.0, 6.0, 0.0])?;
    let half = apply(Op::Cut, &whole, &below)?;
    // Outward: a wall less than nothing thick inward.
    shelled(&half, -2.0, &|p| near(p.distance(Point3::ZERO), 5.0), true)
}
