//! A cube of side 10 between the origin and (10, 10, 10), united with the ball of radius 5 centered
//! at the cube's center, (5, 5, 5). The ball is inscribed: it touches each of the cube's six faces
//! at a single point, the middle of the face, and lies everywhere else strictly inside the cube.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = block(s, [0.0; 3], [10.0; 3])?;
    let b = ball(s, [5.0; 3], 5.0, ID)?;
    apply(
        Op::Union,
        &a,
        &b,
    )
}
