//! Two solid cylinders crossing at right angles. The first, of radius 5, lies along the x axis from
//! x = −15 to x = 15. The second, of radius 3, runs parallel to the y axis from y = −15 to y = 15,
//! its axis raised to the line x = 0, z = 2. Make the solid common to both.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = rod(s, 0, [0.0, 0.0], -15.0, 15.0, 5.0, 0.0)?;
    let b = rod(s, 1, [0.0, 2.0], -15.0, 15.0, 3.0, 0.0)?;
    apply(
        Op::Intersect,
        &a,
        &b,
    )
}
