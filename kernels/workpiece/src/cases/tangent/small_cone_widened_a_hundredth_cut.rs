//! A small cone, its base of radius 0.00075 at z = 0 and its apex 0.0015 above it on the z axis,
//! and a copy whose base is a hundredth wider, radius 0.0007575, with the same base plane and apex.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let small = cone(s, 0.0015, 0.0, 0.00075)?;
    let copy = cone(s, 0.0015, 0.0, 0.0007575)?;
    apply(Op::Cut, &copy, &small)
}
