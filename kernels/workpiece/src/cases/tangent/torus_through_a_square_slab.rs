//! A solid torus about the z axis, the middle circle of its tube of radius 10 in the xy plane and
//! the tube of radius 3, united with a square slab from (−13, −13, −1) to (13, 13, 1).
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = torus(s, 10.0, 3.0, 45.0_f64.to_radians())?;
    let b = block(s, [-13.0, -13.0, -1.0], [13.0, 13.0, 1.0])?;
    apply(Op::Union, &a, &b)
}
