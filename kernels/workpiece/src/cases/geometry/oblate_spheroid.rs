//! A solid oblate spheroid centered on the origin, about the z axis: the ellipsoid (x² + y²)/36 +
//! z²/9 ≤ 1, of radius 6 at its equator in the plane z = 0 and reaching to z = ±3 at its poles. It
//! is the ellipse x²/36 + z²/9 ≤ 1 of the xz plane turned a whole turn about the z axis, its short
//! axis the axis of the turn.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    // `solid` stretched along x, y and z about the origin.
    let stretched = |solid: &Solid, by: [f64; 3]| {
        let most = by.into_iter().fold(1.0, f64::max);
        handmade(solid.mapped(&|p| p * Point3::from_array(by), false, most))
    };
    stretched(&ball(s, [0.0; 3], 6.0, ID)?, [1.0, 1.0, 0.5])
}
