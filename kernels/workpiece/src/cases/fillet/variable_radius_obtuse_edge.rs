//! A regular hexagonal prism from z = 0 to z = 10 on the hexagon of side 6 centered on the z axis
//! whose corners are at (6 cos 60k°, 6 sin 60k°), k = 0, …, 5. Its sides meet at 120° inside it.
//! Round its edge from (6, 0, 0) to (6, 0, 10) with a radius that grows linearly along it: r = 1 +
//! 3z/10, so 1 at the bottom face z = 0 and 4 at the top face z = 10.
use crate::blends::*;
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    let corners: Vec<[f64; 2]> = (0..6)
        .map(|k| {
            let a = (60.0 * f64::from(k)).to_radians();
            [6.0 * a.cos(), 6.0 * a.sin()]
        })
        .collect();
    let prism = prism(polygon(&corners), 0.0, 10.0, 40.0)?;
    let edges = pick(&prism, |a, m, b| {
        !near(a.z, b.z) && near(m.x, 6.0) && near(m.y, 0.0)
    });
    // The radius grows with z, whichever way the edge runs.
    let e = edges.first().copied().unwrap_or(0);
    let up = prism
        .edges
        .get(e)
        .is_some_and(|e| e.point(e.range.0).z < 5.0);
    let shape = if up {
        growing(1.0, 4.0)
    } else {
        growing(4.0, 1.0)
    };
    blended(&prism, &edges, &shape, true)
}
