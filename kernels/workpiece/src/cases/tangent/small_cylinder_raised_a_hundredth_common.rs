//! A small cylinder, of radius 0.00075 and height 0.0015 about the z axis from z = 0, and a copy of
//! it raised by 0.000015 along z, a hundredth of its height. The copy's side lies in the cylinder's
//! own side.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = rod(s, 2, [0.0, 0.0], 0.0, 0.0015, 0.00075, 0.0)?;
    let b = rod(s, 2, [0.0, 0.0], 0.000015, 0.001515, 0.00075, 0.0)?;
    apply(Op::Intersect, &a, &b)
}
