//! A plate, the box from the origin to (40, 30, 5), with a square boss joined to its top: the box
//! from (12, 7, 5) to (28, 23, 15). The boss's four upright edges are convex; where its sides meet
//! the plate's top, z = 5, they make four concave edges, its root. At each of the root's corners
//! one convex edge meets two concave ones. Round the upright edges to radius 3 and the root to
//! radius 2.
use crate::blends::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let plate = block(s, [0.0; 3], [40.0, 30.0, 5.0])?;
    let boss = block(s, [12.0, 7.0, 5.0], [28.0, 23.0, 15.0])?;
    let both = apply(Op::Union, &plate, &boss)?;
    let on_boss = |p: Point3| {
        (12.0 - 1e-6..=28.0 + 1e-6).contains(&p.x) && (7.0 - 1e-6..=23.0 + 1e-6).contains(&p.y)
    };
    // First the boss's upright edges, then the root they make one
    // chain of.
    let upright = pick(&both, |a, m, b| !near(a.z, b.z) && m.z > 5.0 && on_boss(m));
    let rounded = blended(&both, &upright, &round(3.0), true)?;
    let root: Vec<usize> = level(&rounded, 5.0)
        .into_iter()
        .filter(|&e| on_boss(rounded.edges[e].point(rounded.edges[e].middle())))
        .collect();
    blended(&rounded, &root, &round(2.0), true)
}
