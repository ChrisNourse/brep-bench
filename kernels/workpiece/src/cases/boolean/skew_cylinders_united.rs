//! Two solid cylinders of radius 7.5 and length 30, united. The first stands on the z axis, from z
//! = −15 to z = 15. The second's axis starts at (−10, −8, 5) and runs 30 along the direction (6, 3,
//! −1), to about (16.54, 5.27, 0.58): askew to the first, about 8.5° below level and passing about
//! 2.68 beside the z axis.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = rod(s, 2, [0.0, 0.0], -15.0, 15.0, 7.5, 0.0)?;
    let b = rod_along(s, [-10.0, -8.0, 5.0], [6.0, 3.0, -1.0], 30.0, 7.5)?;
    apply(Op::Union, &a, &b)
}
