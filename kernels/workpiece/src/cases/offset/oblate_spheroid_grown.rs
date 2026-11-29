//! The solid oblate spheroid of `geometry/oblate-spheroid`, (x² + y²)/36 + z²/9 ≤ 1, centered on
//! the origin about the z axis, grown by 1: the solid of every point within 1 of it.
use crate::offsets::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    grown(
        &stretched(&ball(s, [0.0; 3], 6.0, ID)?, [1.0, 1.0, 0.5])?,
        1.0,
    )
}
