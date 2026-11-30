//! A rib, the block from the origin to (4, 8, 5): 4 wide, 8 long and 5 tall. Round the two upright
//! edges of its end face y = 8, the one at x = 0 and the one at x = 4, each to radius 1.99999995,
//! 5·10⁻⁸ under half the rib's width.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let rib = block(s, [0.0; 3], [4.0, 8.0, 5.0])?;
    let ends = pick(&rib, |a, _, b| {
        near(a.y, 8.0) && near(b.y, 8.0) && near(a.x, b.x)
    });
    blended(&rib, &ends, &round(1.99999995), true)
}
