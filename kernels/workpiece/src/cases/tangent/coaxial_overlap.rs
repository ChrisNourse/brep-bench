//! Two cylinders of radius 5 on the z axis, the first from z = 0 to z = 10 and the second from z =
//! 6 to z = 16. Unite them.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = rod(s, 2, [0.0, 0.0], 0.0, 10.0, 5.0, 0.0)?;
    let b = rod(s, 2, [0.0, 0.0], 6.0, 16.0, 5.0, FRAC_PI_2)?;
    apply(Op::Union, &a, &b)
}
