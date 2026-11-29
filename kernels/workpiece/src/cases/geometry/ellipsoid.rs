//! A solid ellipsoid centered on the origin, its three semi-axes along the coordinate axes: 6 along
//! x, 4 along y and 3 along z. It is every point with x²/36 + y²/16 + z²/9 ≤ 1.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    // `solid` stretched along x, y and z about the origin.
    let stretched = |solid: &Solid, by: [f64; 3]| {
        let most = by.into_iter().fold(1.0, f64::max);
        handmade(solid.mapped(&|p| p * Point3::from_array(by), false, most))
    };
    let whole = stretched(&ball(s, [0.0; 3], 1.0, ID)?, [6.0, 4.0, 3.0])?;
    Ok(whole)
}
