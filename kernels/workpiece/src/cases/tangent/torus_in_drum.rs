//! A solid torus about the z axis, the middle circle of its tube of radius 10 in the xy plane and
//! the tube of radius 3, united with a cylinder (a drum) of radius 13 on the z axis, from z = −1 to
//! z = 1.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = torus(s, 10.0, 3.0, 0.0)?;
    let b = rod(s, 2, [0.0, 0.0], -1.0, 1.0, 13.0, 0.0)?;
    apply(Op::Union, &a, &b)
}
