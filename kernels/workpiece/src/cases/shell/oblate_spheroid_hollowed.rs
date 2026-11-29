//! The solid oblate spheroid of `geometry/oblate-spheroid`, (x² + y²)/36 + z²/9 ≤ 1, centered on the
//! origin about the z axis, hollowed to a closed wall 1 thick, with no opening: the spheroid less
//! every point of it more than 1 from its outside.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    // `solid` stretched along x, y and z about the origin.
    let stretched = |solid: &Solid, by: [f64; 3]| {
        let most = by.into_iter().fold(1.0, f64::max);
        made(solid.mapped(&|p| p * Point3::from_array(by), false, most))
    };
    let spheroid = stretched(&ball(s, [0.0; 3], 6.0, ID)?, [1.0, 1.0, 0.5])?;
    hollowed(&spheroid, 1.0)
}
