//! The solid common to two cylinders of radius 0.003 and length 0.02 that cross at right angles at
//! the origin: a Steinmetz bicylinder a few microns across, if a unit is a millimetre. The first
//! runs along the x axis from x = −0.01 to x = 0.01, the second along the y axis from y = −0.01 to
//! y = 0.01. Neither cylinder's end is reached.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = rod(s, 0, [0.0, 0.0], -0.01, 0.01, 0.003, 0.0)?;
    let b = rod(s, 1, [0.0, 0.0], -0.01, 0.01, 0.003, 0.0)?;
    apply(Op::Intersect, &a, &b)
}
