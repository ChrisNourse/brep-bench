//! Five balls, none of them sharing a center:
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = ball(s, [0.0; 3], 10.0, ID)?;
    let b = ball(s, [1.0, 0.0, 0.0], 8.0, ID)?;
    let c = ball(s, [1.0, 1.0, 0.0], 6.0, ID)?;
    let d = ball(s, [1.0, 1.0, 1.0], 4.0, ID)?;
    let e = ball(s, [1.0, 1.5, 1.5], 2.0, ID)?;
    let outer = apply(Op::Cut, &a, &b)?;
    let middle = apply(Op::Cut, &c, &d)?;
    apply(Op::Union, &apply(Op::Union, &outer, &middle)?, &e)
}
