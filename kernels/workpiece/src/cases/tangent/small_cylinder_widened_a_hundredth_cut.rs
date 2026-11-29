//! A small cylinder, of radius 0.00075 and height 0.0015 about the z axis from z = 0, and a copy a
//! hundredth wider, of radius 0.0007575, on the same axis between the same two planes.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = rod(s, 2, [0.0, 0.0], 0.0, 0.0015, 0.00075, 0.0)?;
    let b = rod(s, 2, [0.0, 0.0], 0.0, 0.0015, 0.0007575, 0.0)?;
    apply(Op::Cut, &b, &a)
}
