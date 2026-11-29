//! The block under a bicubic Bézier dome of `nurbs/bezier-dome`: standing on the square 0 ≤ x ≤ 20,
//! 0 ≤ y ≤ 20 of the xy plane, its floor flat at z = 0, its four sides upright in the planes x = 0,
//! x = 20, y = 0 and y = 20, and its top the bicubic Bézier patch whose sixteen control points are
//! Pᵢⱼ = (20i/3, 20j/3, zᵢⱼ), i, j = 0, 1, 2, 3, at these heights zᵢⱼ (row i, x = 20i/3; column j,
//! y = 20j/3):
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    let dome = bezier_dome()?;
    let edge = pick(&dome, |a, m, b| {
        near(a.y, 0.0) && near(m.y, 0.0) && near(b.y, 0.0) && m.z > 1.0
    });
    blended(&dome, &edge, &round(1.0), true)
}
