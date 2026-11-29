//! A cylinder of radius 5 and height 10 about the z axis from z = 0, less a cylinder of radius
//! 4.99997 on the same axis between the same two planes.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = rod(s, 2, [0.0, 0.0], 0.0, 10.0, 5.0, 0.0)?;
    let b = rod(s, 2, [0.0, 0.0], 0.0, 10.0, 4.99997, 0.0)?;
    apply(Op::Cut, &a, &b)
}
