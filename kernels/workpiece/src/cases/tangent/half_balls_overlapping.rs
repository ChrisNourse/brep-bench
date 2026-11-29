//! Two halves of the ball of radius 5 centered on the origin: the first is the half with z ≥ 0, the
//! second the half with x ≥ 0. Unite them.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let far = 100.0;
    let first = ball(s, [0.0; 3], 5.0, ID)?;
    let below = block(s, [-far, -far, -far], [far, far, 0.0])?;
    let first = apply(Op::Cut, &first, &below)?;
    let second = ball(s, [0.0; 3], 5.0, rotation_y(FRAC_PI_2))?;
    let behind = block(s, [-far, -far, -far], [0.0, far, far])?;
    let second = apply(Op::Cut, &second, &behind)?;
    apply(Op::Union, &first, &second)
}
