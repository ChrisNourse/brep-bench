//! A plate shaped like a plus sign: its outline in the xy plane is the polygon through (3, 0), (6,
//! 0), (6, 3), (9, 3), (9, 6), (6, 6), (6, 9), (3, 9), (3, 6), (0, 6), (0, 3) and (3, 3), a square
//! 3 × 3 with an arm 3 × 3 on each of its four sides, extruded 2 along +z. Grow it by 1: the solid
//! of every point within 1 of the plate.
use crate::offsets::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let plus = blocks(
        s,
        &[
            ([3.0, 0.0, 0.0], [6.0, 9.0, 2.0]),
            ([0.0, 3.0, 0.0], [9.0, 6.0, 2.0]),
        ],
    )?;
    grown(&plus, 1.0)
}
