//! Three balls united one after another: a ball of radius 5 centered on the origin, a ball of
//! radius 4 centered on (7, 0, 0), and a ball of radius 3 centered on (10, 4, 0). Unite the first
//! two, then unite the third with that.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = ball(s, [0.0; 3], 5.0, ID)?;
    let b = ball(s, [7.0, 0.0, 0.0], 4.0, ID)?;
    let c = ball(s, [10.0, 4.0, 0.0], 3.0, ID)?;
    apply(Op::Union, &apply(Op::Union, &a, &b)?, &c)
}
