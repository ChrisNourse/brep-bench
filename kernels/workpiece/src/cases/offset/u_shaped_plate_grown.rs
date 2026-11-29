//! A U-shaped plate: its outline in the xy plane is the polygon through (0, 0), (9, 0), (9, 9), (6,
//! 9), (6, 3), (3, 3), (3, 9) and (0, 9), a square 9 × 9 with a slot 3 wide cut 6 deep into it from
//! the side y = 9, extruded 2 along +z. Grow it by 1: the solid of every point within 1 of the
//! plate.
use crate::offsets::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let square = block(s, [0.0; 3], [9.0, 9.0, 2.0])?;
    let slot = block(s, [3.0, 3.0, -1.0], [6.0, 10.0, 3.0])?;
    grown(&apply(Op::Cut, &square, &slot)?, 1.0)
}
