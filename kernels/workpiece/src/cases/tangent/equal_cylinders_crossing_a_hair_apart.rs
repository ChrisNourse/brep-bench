//! Two solid cylinders of radius 3.5 and length 14 that cross at right angles, and their common
//! part. The first lies along the x axis, from x = −7 to x = 7. The second runs parallel to the y
//! axis, from y = −7 to y = 7, with its axis on the line x = 0, z = 0.0002, so that the two axes
//! pass 2·10⁻⁴ apart instead of meeting.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = rod(s, 0, [0.0, 0.0], -7.0, 7.0, 3.5, 0.0)?;
    let b = rod(s, 1, [0.0, 0.0002], -7.0, 7.0, 3.5, 0.0)?;
    apply(Op::Intersect, &a, &b)
}
