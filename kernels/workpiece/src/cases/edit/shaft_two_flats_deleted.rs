//! A shaft, the cylinder of radius 5 about the z axis from z = 0 to z = 20, with two opposite flats
//! milled along its whole length: everything with |x| > 4 cut away. Each flat is a strip of a plane,
//! x = 4 and x = −4, from y = −3 to y = 3, running from one end of the shaft to the other, and the
//! shaft's cylinder is left in two pieces between them.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let shaft = rod(s, 2, [0.0, 0.0], 0.0, 20.0, 5.0, 0.0)?;
    let right = block(s, [4.0, -6.0, -1.0], [6.0, 6.0, 21.0])?;
    let left = block(s, [-6.0, -6.0, -1.0], [-4.0, 6.0, 21.0])?;
    let milled = apply(Op::Cut, &apply(Op::Cut, &shaft, &right)?, &left)?;
    let flats = faces_at(&milled, |p| near(p.x.abs(), 4.0));
    deleted(&milled, &flats)
}
