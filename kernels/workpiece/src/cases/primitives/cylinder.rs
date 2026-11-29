//! A solid cylinder of radius 5 and height 10 whose axis is the z axis, standing on the xy plane:
//! it runs from z = 0 to z = 10.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    rod(s, 2, [0.0, 0.0], 0.0, 10.0, 5.0, 0.0)
}
