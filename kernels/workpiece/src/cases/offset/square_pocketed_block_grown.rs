//! The block from (0, 0, 0) to (20, 20, 6) with a square pocket cut down into its top: the square
//! from (6, 6) to (14, 14), its sides parallel to the block's and its corners square, from the top
//! down to a flat floor at z = 3. Grow it by 1: the solid of every point within 1 of the pocketed
//! block.
use crate::offsets::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let whole = block(s, [0.0; 3], [20.0, 20.0, 6.0])?;
    let pocket = block(s, [6.0, 6.0, 3.0], [14.0, 14.0, 7.0])?;
    grown(&apply(Op::Cut, &whole, &pocket)?, 1.0)
}
