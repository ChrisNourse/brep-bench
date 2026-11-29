//! A block −12 ≤ x ≤ 12, −8 ≤ y ≤ 8, 0 ≤ z ≤ 8, with a hole of elliptic section bored straight
//! through it along the z axis: everything with x²/36 + y²/9 < 1 (semi-axes 6 along x and 3 along
//! y) is removed, from the bottom face to the top. The hole's wall stays clear of the block's
//! sides, 6 from the ends at x = ±12 and 5 from the sides at y = ±8. If you cut it with an elliptic
//! cylinder, make it run past both faces.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    // `solid` stretched along x, y and z about the origin.
    let stretched = |solid: &Solid, by: [f64; 3]| {
        let most = by.into_iter().fold(1.0, f64::max);
        handmade(solid.mapped(&|p| p * Point3::from_array(by), false, most))
    };
    let whole = block(s, [-12.0, -8.0, 0.0], [12.0, 8.0, 8.0])?;
    let bore = stretched(
        &rod(s, 2, [0.0, 0.0], -1.0, 9.0, 1.0, 0.0)?,
        [6.0, 3.0, 1.0],
    )?;
    apply(Op::Cut, &whole, &bore)
}
