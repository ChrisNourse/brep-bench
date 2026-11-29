//! Two cylinders of radius 5 and length 30 that cross at right angles. The first lies along the x
//! axis, from x = −15 to 15; the second along the y axis, from y = −15 to 15. Make their union.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = rod(s, 0, [0.0, 0.0], -15.0, 15.0, 5.0, 0.0)?;
    let b = rod(s, 1, [0.0, 0.0], -15.0, 15.0, 5.0, 0.0)?;
    apply(
        Op::Union,
        &a,
        &b,
    )
}
