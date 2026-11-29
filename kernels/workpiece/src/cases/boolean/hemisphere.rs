//! A ball of radius 5 centered on the origin, with everything below the xy plane cut away.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let far = 100.0;
    let a = ball(s, [0.0; 3], 5.0, ID)?;
    let b = block(s, [-far, -far, -far], [far, far, 0.0])?;
    apply(Op::Cut, &a, &b)
}
