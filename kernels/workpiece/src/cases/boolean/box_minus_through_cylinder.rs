//! Take a cube of side 10 between the origin and (10, 10, 10). Drill a hole of radius 3 straight
//! through it along z, centered at x = 5, y = 5. If you cut the hole with a cylinder, make it run
//! past both faces: from z = −1 to z = 11.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = block(s, [0.0; 3], [10.0; 3])?;
    let b = rod(s, 2, [5.0, 5.0], -1.0, 11.0, 3.0, 0.0)?;
    apply(Op::Cut, &a, &b)
}
