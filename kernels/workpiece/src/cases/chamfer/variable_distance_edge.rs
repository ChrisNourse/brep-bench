//! A cube of side 10 between the origin and (10, 10, 10). Chamfer the edge where its faces x = 10
//! and y = 10 meet, the line from (10, 10, 0) to (10, 10, 10), with a distance on the face x = 10
//! that grows linearly along the edge, d₁ = 1 + z/5, from 1 at the bottom to 3 at the top, and a
//! constant distance d₂ = 2 on the face y = 10.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let cube = block(s, [0.0; 3], [10.0; 3])?;
    let edges = pick(&cube, |_, m, _| near(m.x, 10.0) && near(m.y, 10.0));
    let edge = &cube.edges[edges[0]];
    // d₁ grows with z, whichever way the edge runs, across the face
    // x = 10, whichever of its two faces the kernel takes first.
    let (low, high) = if edge.point(edge.range.0).z < 5.0 {
        (1.0, 3.0)
    } else {
        (3.0, 1.0)
    };
    let on_x = faces_at(&cube, |p| near(p.x, 10.0)).contains(&first_face(&cube, edges[0]));
    let shape = if on_x {
        flat_growing(low, 2.0, [high, 2.0])
    } else {
        flat_growing(2.0, low, [2.0, high])
    };
    blended(&cube, &edges, &shape, true)
}
