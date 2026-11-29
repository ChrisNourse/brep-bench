//! A cube of side 10 between the origin and (10, 10, 10), with a saw cut a millionth wide down into
//! it from the top. The slot is the block between x = 5 and x = 5.000001, running right through the
//! cube in y, from y = 0 to y = 10, and from z = 5 up through the top face. If you cut it with a
//! block, make that block run past the cube's front, back and top.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = block(s, [0.0; 3], [10.0; 3])?;
    let b = block(s, [5.0, -1.0, 5.0], [5.000_001, 11.0, 11.0])?;
    apply(Op::Cut, &a, &b)
}
