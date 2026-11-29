//! A stepped shaft on the z axis, made one solid. The first cylinder has radius 5 and runs from z =
//! 0 to z = 10. The second has radius 3 and runs from z = 10 to z = 20, standing on top of the
//! first.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = rod(s, 2, [0.0, 0.0], 0.0, 10.0, 5.0, 0.0)?;
    let b = rod(s, 2, [0.0, 0.0], 10.0, 20.0, 3.0, 0.0)?;
    apply(Op::Union, &a, &b)
}
