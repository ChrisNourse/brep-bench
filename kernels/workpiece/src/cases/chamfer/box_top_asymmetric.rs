//! A box from the origin to (20, 10, 6). Chamfer the four edges around its top face z = 6, each
//! with distance 1 measured across the top face and distance 2 measured down the side face: the
//! chamfer of the edge at y = 10, z = 6 is the plane through the lines y = 9, z = 6 and y = 10, z =
//! 4, and the other three likewise.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let mut solid = block(s, [0.0; 3], [20.0, 10.0, 6.0])?;
    // 1 across the top and 2 down the sides: the edges whose
    // first face is the top, then the others.
    for top_first in [true, false] {
        let edges: Vec<usize> = pick(&solid, |_, m, _| {
            near(m.z, 6.0)
                && (near(m.x, 0.0) || near(m.x, 20.0) || near(m.y, 0.0) || near(m.y, 10.0))
        })
        .into_iter()
        .filter(|&e| is_top(&solid, first_face(&solid, e)) == top_first)
        .collect();
        if edges.is_empty() {
            continue;
        }
        let shape = if top_first {
            flat(1.0, 2.0)
        } else {
            flat(2.0, 1.0)
        };
        solid = blended(&solid, &edges, &shape, false)?;
    }
    Ok(solid)
}
