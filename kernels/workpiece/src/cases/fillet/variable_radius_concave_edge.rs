//! An L-shaped block 10 deep: the L through (0, 0), (20, 0), (20, 4), (6, 4), (6, 12), (0, 12), as
//! (x, z), extruded from y = 0 to y = 10. It is a foot from the origin to (20, 10, 4) with an
//! upright from the origin to (6, 10, 12) standing on its end, and its one inside edge is the line
//! from (6, 0, 4) to (6, 10, 4), where the foot's top z = 4 meets the upright's face x = 6.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let foot = block(s, [0.0; 3], [20.0, 10.0, 4.0])?;
    let upright = block(s, [0.0; 3], [6.0, 10.0, 12.0])?;
    let l = apply(Op::Union, &foot, &upright)?;
    let edges = pick(&l, |_, m, _| near(m.x, 6.0) && near(m.z, 4.0));
    // The radius grows with y, whichever way the edge runs.
    let e = edges.first().copied().unwrap_or(0);
    let up = l.edges.get(e).is_some_and(|e| e.point(e.range.0).y < 5.0);
    let shape = if up {
        growing(1.0, 3.0)
    } else {
        growing(3.0, 1.0)
    };
    blended(&l, &edges, &shape, true)
}
