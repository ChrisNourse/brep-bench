//! A cube of side 10 between the origin and (10, 10, 10). Round the edge where its faces x = 10 and
//! y = 10 meet, the line from (10, 10, 0) to (10, 10, 10), with a radius that shrinks linearly
//! along it to nothing: r = 2 − z/5, so 2 at the bottom face z = 0 and 0 at the top face z = 10.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let cube = block(s, [0.0; 3], [10.0; 3])?;
    let edges = pick(&cube, |_, m, _| near(m.x, 10.0) && near(m.y, 10.0));
    // The radius shrinks with z to nothing at the top, whichever way
    // the edge runs.
    let up = cube.edges[edges[0]].point(cube.edges[edges[0]].range.0).z < 5.0;
    let shape = if up {
        growing(2.0, 0.0)
    } else {
        growing(0.0, 2.0)
    };
    blended(&cube, &edges, &shape, true)
}
