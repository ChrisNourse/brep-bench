//! A prism 5 high, from z = 0 to z = 5, on the L-shaped hexagon (0, 0), (9, 0), (9, 3), (3, 3), (3,
//! 7), (0, 7): an arm 9 by 3 along x and an arm 3 by 7 along y. Its one concave edge is the upright
//! edge from (3, 3, 0) to (3, 3, 5). Round every other edge to radius 1 in one operation, the five
//! convex upright edges and the six edges of the top and the six of the bottom, and leave the
//! concave edge sharp.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let along_x = block(s, [0.0; 3], [9.0, 3.0, 5.0])?;
    let along_y = block(s, [0.0; 3], [3.0, 7.0, 5.0])?;
    let l = apply(Op::Union, &along_x, &along_y)?;
    // Every edge but the inside one, upright at (3, 3).
    let convex = pick(&l, |_, m, _| !(near(m.x, 3.0) && near(m.y, 3.0)));
    blended(&l, &convex, &round(1.0), true)
}
