//! A flat lug: a plate from (0, −5, 0) to (80, 5, 40), so it is 80 long in x, 40 tall in z and 10
//! thick in y. A round pin hole of radius 8 goes straight through its thickness, along y, its axis
//! the line x = 60, z = 20. If you cut the hole with a cylinder, make it run past both faces of the
//! plate.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let plate = block(s, [0.0, -5.0, 0.0], [80.0, 5.0, 40.0])?;
    let pin = rod(s, 1, [60.0, 20.0], -6.0, 6.0, 8.0, 0.0)?;
    apply(Op::Cut, &plate, &pin)
}
