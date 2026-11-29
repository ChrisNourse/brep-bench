//! Two cubes of side 10, side by side: the first between the origin and (10, 10, 10), the second
//! between (10, 0, 0) and (20, 10, 10). Join them into one solid. They touch along a whole face,
//! which must disappear from the result.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = block(s, [0.0; 3], [10.0; 3])?;
    let b = block(s, [10.0, 0.0, 0.0], [20.0, 10.0, 10.0])?;
    apply(Op::Union, &a, &b)
}
