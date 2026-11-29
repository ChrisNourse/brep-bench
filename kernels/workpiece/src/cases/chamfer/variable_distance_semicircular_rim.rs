//! The half cylinder of `fillet/variable-radius-semicircular-rim`: the half of the cylinder of
//! radius 5 on the z axis, from z = 0 to z = 6, on the side x ≥ 0, its flat face in the plane x =
//! 0.
use crate::prelude::*;
use std::f64::consts::PI;

pub fn build(s: &mut Scene) -> Built {
    let far = 100.0;
    // (Its seam turned to the half that is cut away.)
    let post = rod(s, 2, [0.0, 0.0], 0.0, 6.0, 5.0, PI)?;
    let back = block(s, [-far, -far, -far], [0.0, far, far])?;
    let half = apply(Op::Cut, &post, &back)?;
    let rim = pick(&half, |_, m, _| near(m.z, 6.0) && m.x > 1.0);
    // The distance grows round the z axis from φ = −90° (y = −5) to 90°,
    // whichever way the rim runs: evenly by its length, as by φ.
    let edge = &half.edges[rim[0]];
    let (from, to) = if edge.point(edge.range.0).y < 0.0 {
        (1.0, 2.0)
    } else {
        (2.0, 1.0)
    };
    let shape = flat_growing(from, from, [to, to]);
    blended(&half, &rim, &shape, true)
}
