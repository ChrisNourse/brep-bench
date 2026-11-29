//! A solid paraboloid of revolution about the z axis, a cup with its vertex at the origin, filled
//! up to the plane z = 5: every point with x² + y² ≤ 10z and z ≤ 5. Unite it with a ball of radius
//! 5 centered at (0, 0, 5).
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = paraboloid(s, 10.0, 5.0)?;
    let b = ball(s, [0.0, 0.0, 5.0], 5.0, ID)?;
    apply(Op::Union, &a, &b)
}
