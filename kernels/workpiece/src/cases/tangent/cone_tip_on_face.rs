//! A block from (−10, −10, 0) to (10, 10, 10), united with a solid cone on the z axis whose apex is
//! at the origin, the middle of the block's bottom face, and whose flat base is the disk of radius
//! 5 in the plane z = 15.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = block(s, [-10.0, -10.0, 0.0], [10.0, 10.0, 10.0])?;
    let b = cone(s, 0.0, 15.0, 5.0)?;
    apply(Op::Union, &a, &b)
}
