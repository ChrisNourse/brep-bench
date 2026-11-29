//! Two solid cylinders of radius 5 and length 30 that cross at right angles and barely overlap. The
//! first lies along the x axis, from x = −15 to x = 15. The second runs parallel to the y axis,
//! from y = −15 to y = 15, with its axis on the line x = 0, z = 9.99. Make the solid common to
//! both.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = rod(s, 0, [0.0, 0.0], -15.0, 15.0, 5.0, 0.0)?;
    let b = rod(s, 1, [0.0, 9.99], -15.0, 15.0, 5.0, 0.0)?;
    apply(Op::Intersect, &a, &b)
}
