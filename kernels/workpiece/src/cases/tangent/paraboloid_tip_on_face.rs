//! A block from (−10, −10, 0) to (10, 10, 10), united with a solid paraboloid of revolution about
//! the z axis whose vertex is at the origin, the middle of the block's bottom face: every point
//! with x² + y² ≤ 8z and z ≤ 12.5. Its side is the paraboloid x² + y² = 8z, and its top a flat disk
//! of radius 10 at z = 12.5.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = block(s, [-10.0, -10.0, 0.0], [10.0, 10.0, 10.0])?;
    let b = paraboloid(s, 8.0, 12.5)?;
    apply(Op::Union, &a, &b)
}
