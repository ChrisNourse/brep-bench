//! A small cylinder, of radius 0.00075 and height 0.0015 about the z axis from z = 0, and a copy of
//! it slid 0.000015 along x, a fiftieth of its radius. The two share their top and bottom planes,
//! and their sides cross in two vertical lines, in the plane x = 0.0000075.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = rod(s, 2, [0.0, 0.0], 0.0, 0.0015, 0.00075, 0.0)?;
    let b = rod(s, 2, [0.000015, 0.0], 0.0, 0.0015, 0.00075, 0.0)?;
    apply(Op::Intersect, &a, &b)
}
