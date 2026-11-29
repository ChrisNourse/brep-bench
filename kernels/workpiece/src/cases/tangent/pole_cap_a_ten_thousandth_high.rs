//! A ball of radius 5 centered on the origin, and the half-space above the plane z = 4.9999, which
//! lies 10⁻⁴ below the ball's top. Make the solid common to both: the cap of the ball 10⁻⁴ high,
//! every point of the ball with z ≥ 4.9999. If you cut with a block, make it reach past the ball on
//! every side but its floor.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let far = 100.0;
    let a = ball(s, [0.0; 3], 5.0, ID)?;
    let b = block(s, [-far, -far, 4.9999], [far, far, far])?;
    apply(Op::Intersect, &a, &b)
}
