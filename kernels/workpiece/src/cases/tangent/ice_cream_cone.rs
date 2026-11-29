//! A ball of radius 15 centered on the origin, united with a solid cone on the z axis whose apex is
//! at (0, 0, −25) and whose flat base is the disk of radius 12 in the plane z = −9, 16 above the
//! apex.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = ball(s, [0.0; 3], 15.0, ID)?;
    let b = cone(s, -25.0, -9.0, 12.0)?;
    apply(Op::Union, &a, &b)
}
