//! A plate 14 by 8 by 4, from the origin to (14, 8, 4), drilled straight down through along z by
//! two holes of radius 1.25, centered at (3.5, 4) and (10.5, 4). Then cross-drill it along its
//! length by a bore of radius 1.4 on the line y = 4.5, z = 2, running right through from the end x
//! = 0 to the end x = 14 (if you cut it with a cylinder, make it run past both ends).
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let mut plate = block(s, [0.0; 3], [14.0, 8.0, 4.0])?;
    for x in [3.5, 10.5] {
        let hole = rod(s, 2, [x, 4.0], -1.0, 5.0, 1.25, 0.0)?;
        plate = apply(Op::Cut, &plate, &hole)?;
    }
    let bore = rod(s, 0, [4.5, 2.0], -1.0, 15.0, 1.4, 0.0)?;
    apply(Op::Cut, &plate, &bore)
}
