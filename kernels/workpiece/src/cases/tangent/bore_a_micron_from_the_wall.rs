//! A cylinder of radius 5 on the z axis, from z = 0 to z = 10, with a hole of radius 4 bored right
//! through it along z, its axis the line x = 0.999999, y = 0. The hole stays inside the cylinder,
//! but only just: at (5, 0, z) the wall between them is 10⁻⁶ thick, a millionth of the cylinder's
//! radius. If you cut the hole with a cylinder, make it run past both ends: from z = −1 to z = 11.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = rod(s, 2, [0.0, 0.0], 0.0, 10.0, 5.0, 0.0)?;
    let b = rod(s, 2, [0.999999, 0.0], -1.0, 11.0, 4.0, 0.0)?;
    apply(Op::Cut, &a, &b)
}
