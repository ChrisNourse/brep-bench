//! The solid prolate spheroid (x² + y²)/9 + z²/36 ≤ 1, centered on the origin about the z axis: the
//! ellipse x²/9 + z²/36 ≤ 1 of the xz plane turned a whole turn about the z axis, its long axis the
//! axis of the turn, of radius 3 at its equator and reaching to z = ±6 at its poles. Hollow it to a
//! closed wall 1 thick, with no opening: the spheroid less every point of it more than 1 from its
//! outside.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    // `solid` stretched along x, y and z about the origin.
    let stretched = |solid: &Solid, by: [f64; 3]| {
        let most = by.into_iter().fold(1.0, f64::max);
        made(solid.mapped(&|p| p * Point3::from_array(by), false, most))
    };
    let spheroid = stretched(&ball(s, [0.0; 3], 3.0, ID)?, [1.0, 1.0, 2.0])?;
    hollowed(&spheroid, 1.0)
}
