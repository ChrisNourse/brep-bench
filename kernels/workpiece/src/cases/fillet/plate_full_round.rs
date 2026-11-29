//! A plate from the origin to (40, 30, 6). Round all twelve of its edges to radius 3, half its
//! thickness, in one operation. The result is the union of every ball of radius 3 inside the plate:
//! the plate made 3 smaller on every side, which leaves the rectangle 34 × 24 at z = 3 from (3, 3,
//! 3) to (37, 27, 3), then swelled by 3.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let plate = block(s, [0.0; 3], [40.0, 30.0, 6.0])?;
    blended(&plate, &pick(&plate, |_, _, _| true), &round(3.0), true)
}
