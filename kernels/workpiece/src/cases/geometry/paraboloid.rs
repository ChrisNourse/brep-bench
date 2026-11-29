//! A solid paraboloid of revolution about the z axis, its vertex at the origin, filled up to the
//! plane z = 8: every point with x² + y² ≤ 8z and z ≤ 8. Its curved side is the paraboloid x² + y²
//! = 8z, of focal length 2, which is smooth at its vertex and widens to a circle of radius 8 at z =
//! 8, where a flat disk closes it.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    paraboloid(s, 8.0, 8.0)
}
