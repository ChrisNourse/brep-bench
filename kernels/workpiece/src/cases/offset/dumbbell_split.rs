//! A dumbbell-shaped plate: its outline in the xy plane is the polygon through (0, 0), (10, 0),
//! (10, 4), (14, 4), (14, 0), (24, 0), (24, 10), (14, 10), (14, 6), (10, 6), (10, 10) and (0, 10),
//! two 10 × 10 squares joined by a neck 4 long and 2 wide, extruded 6 along +z.
use crate::offsets::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let dumbbell = blocks(
        s,
        &[
            ([0.0, 0.0, 0.0], [10.0, 10.0, 6.0]),
            ([10.0, 4.0, 0.0], [14.0, 6.0, 6.0]),
            ([14.0, 0.0, 0.0], [24.0, 10.0, 6.0]),
        ],
    )?;
    grown(&dumbbell, -1.5)
}
