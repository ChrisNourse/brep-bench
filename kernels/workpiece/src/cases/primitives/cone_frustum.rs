//! A truncated cone on the z axis, from z = 0 to z = 6, of radius 5 at its base (z = 0) and radius
//! 2 at its top (z = 6).
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    setup(s.turned(
        [0.0; 3],
        upright(),
        &[[0.0, 0.0], [5.0, 0.0], [2.0, 6.0], [0.0, 6.0]],
        None,
        None,
    ))
}
