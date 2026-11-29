//! A plate shaped like a plus sign, as in `offset/plus-shaped-plate-grown` but 4 thick: its outline
//! in the xy plane is the polygon through (3, 0), (6, 0), (6, 3), (9, 3), (9, 6), (6, 6), (6, 9),
//! (3, 9), (3, 6), (0, 6), (0, 3) and (3, 3), extruded 4 along +z. Shrink it by 1: keep every point
//! of it at least 1 from its boundary.
use crate::offsets::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let plus = blocks(
        s,
        &[
            ([3.0, 0.0, 0.0], [6.0, 9.0, 4.0]),
            ([0.0, 3.0, 0.0], [9.0, 6.0, 4.0]),
        ],
    )?;
    grown(&plus, -1.0)
}
