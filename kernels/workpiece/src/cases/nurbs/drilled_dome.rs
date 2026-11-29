//! The block under the bicubic Bézier dome of `nurbs/bezier-dome`, with a round hole drilled
//! straight down through it.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let drill = rod(s, 2, [12.0, 8.0], -1.0, 30.0, 3.0, 0.0)?;
    apply(Op::Cut, &bezier_dome()?, &drill)
}
