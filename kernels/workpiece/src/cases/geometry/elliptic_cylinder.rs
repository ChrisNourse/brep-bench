//! A solid elliptic cylinder standing on the xy plane: the ellipse x²/25 + y²/9 ≤ 1 (semi-axes 5
//! along x and 3 along y, centered on the z axis) in the plane z = 0, extruded straight up to z =
//! 10. It has two flat elliptic ends and one curved side, which is not a circular cylinder
//! anywhere.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    // `solid` stretched along x, y and z about the origin.
    let stretched = |solid: &Solid, by: [f64; 3]| {
        let most = by.into_iter().fold(1.0, f64::max);
        handmade(solid.mapped(&|p| p * Point3::from_array(by), false, most))
    };
    stretched(
        &rod(s, 2, [0.0, 0.0], 0.0, 10.0, 1.0, 0.0)?,
        [5.0, 3.0, 1.0],
    )
}
