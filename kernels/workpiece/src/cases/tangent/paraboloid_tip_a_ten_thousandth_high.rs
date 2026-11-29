//! The solid paraboloid of `geometry/paraboloid`, every point with x² + y² ≤ 8z and z ≤ 8, and the
//! half-space below the plane z = 10⁻⁴. Make the solid common to both: the paraboloid's tip, every
//! point with x² + y² ≤ 8z and z ≤ 10⁻⁴. If you cut with a block, make it reach past the paraboloid
//! on every side but its top.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let far = 100.0;
    let a = paraboloid(s, 8.0, 8.0)?;
    let b = block(s, [-far, -far, -far], [far, far, 1e-4])?;
    apply(Op::Intersect, &a, &b)
}
