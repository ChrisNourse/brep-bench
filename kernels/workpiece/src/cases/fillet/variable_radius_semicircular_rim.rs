//! A half cylinder: the half of the cylinder of radius 5 on the z axis, from z = 0 to z = 6, on the
//! side x ≥ 0. Its flat face is the rectangle in the plane x = 0 from (0, −5, 0) to (0, 5, 6), and
//! its top is the half disk of radius 5 at z = 6.
use crate::prelude::*;
use std::f64::consts::PI;

pub fn build(s: &mut Scene) -> Built {
    let far = 100.0;
    let post = rod(s, 2, [0.0, 0.0], 0.0, 6.0, 5.0, PI)?;
    let back = block(s, [-far, -far, -far], [0.0, far, far])?;
    let half = apply(Op::Cut, &post, &back)?;
    let rim = pick(&half, |_, m, _| near(m.z, 6.0) && m.x > 1.0);
    // The radius grows round the z axis from φ = −90° (y = −5) to 90°,
    // whichever way the rim runs: evenly by its length, as by φ.
    let edge = &half.edges[rim[0]];
    let up = edge.point(edge.range.0).y < 0.0;
    let shape = if up {
        growing(1.0, 2.0)
    } else {
        growing(2.0, 1.0)
    };
    blended(&half, &rim, &shape, true)
}
