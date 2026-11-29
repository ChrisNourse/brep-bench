//! Two cubes of side 10, joined into one solid. The first lies between the origin and (10, 10, 10).
//! The second lies between (5, 0, 10) and (15, 10, 20): it stands on the first, and its bottom
//! covers half of the first's top.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = block(s, [0.0; 3], [10.0; 3])?;
    let b = block(s, [5.0, 0.0, 10.0], [15.0, 10.0, 20.0])?;
    apply(Op::Union, &a, &b)
}
