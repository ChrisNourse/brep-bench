//! Two blocks 10 high, both standing on the xy plane. The first spans x and y from 0 to 10; the
//! second spans x and y from 5 to 15. Cut the second away from the first.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = block(s, [0.0, 0.0, 0.0], [10.0, 10.0, 10.0])?;
    let b = block(s, [5.0, 5.0, 0.0], [15.0, 15.0, 10.0])?;
    let op = Op::Cut;
    apply(op, &a, &b)
}
