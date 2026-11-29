//! The ellipsoid x²/36 + y²/16 + z²/9 ≤ 1 (semi-axes 6 along x, 4 along y and 3 along z, centered
//! on the origin), with everything below the plane z = 0 cut away. What is left is its upper half:
//! a dome standing on the flat ellipse x²/36 + y²/16 ≤ 1 in the plane z = 0, rising to 3 at its
//! top.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let far = 100.0;
    // `solid` stretched along x, y and z about the origin.
    let stretched = |solid: &Solid, by: [f64; 3]| {
        let most = by.into_iter().fold(1.0, f64::max);
        handmade(solid.mapped(&|p| p * Point3::from_array(by), false, most))
    };
    let whole = stretched(&ball(s, [0.0; 3], 1.0, ID)?, [6.0, 4.0, 3.0])?;
    let below = block(s, [-far, -far, -far], [far, far, 0.0])?;
    apply(Op::Cut, &whole, &below)
}
