//! A cone, its base of radius 5 at z = 0 and its apex 10 above it on the z axis, less a cone of
//! base radius 4.999 with the same base plane and the same apex.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = cone(s, 10.0, 0.0, 5.0)?;
    let b = cone(s, 10.0, 0.0, 4.999)?;
    apply(Op::Cut, &a, &b)
}
