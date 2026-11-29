//! A cylinder of radius 5 on the z axis, from z = 0 to z = 10, with a hole of radius 3 bored along
//! the axis. If you cut the hole with a cylinder, make it run past both ends: from z = −1 to z =
//! 11.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = rod(s, 2, [0.0, 0.0], 0.0, 10.0, 5.0, 0.0)?;
    let (from, to) = (-1.0, 11.0);
    let b = rod(s, 2, [0.0, 0.0], from, to, 3.0, 0.0)?;
    apply(Op::Cut, &a, &b)
}
