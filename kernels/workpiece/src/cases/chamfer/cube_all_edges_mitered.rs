//! A cube of side 10 between the origin and (10, 10, 10). Chamfer all twelve of its edges, each
//! with the same distance 2 on both of its faces: an edge's chamfer is the plane through the two
//! lines, one on each of its faces, at distance 2 from the edge. No face closes a corner: each
//! chamfer runs on until it meets the others, so the three at each corner meet in a point, the
//! corner mitered.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let cube = block(s, [0.0; 3], [10.0; 3])?;
    let all = pick(&cube, |_, _, _| true);
    blended(&cube, &all, &flat(2.0, 2.0), false)
}
