//! A cylinder of radius 6 on the z axis from z = 0 to z = 10, with its top rim beveled 2 back on each
//! face: the cylinder from z = 0 to z = 8 with a cone frustum on it, from radius 6 at z = 8 to radius
//! 4 at z = 10. The bevel is the frustum's side.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let post = rod(s, 2, [0.0, 0.0], 0.0, 10.0, 6.0, 0.0)?;
    let rim = pick(&post, |_, m, _| near(radius(m), 6.0) && near(m.z, 10.0));
    let beveled = blended(&post, &rim, &flat(2.0, 2.0), true)?;
    let bevel = faces_at(&beveled, |p| {
        on_cone(p, (6.0, 8.0), (4.0, 10.0)) && p.z > 8.0 - 1e-6
    });
    deleted(&beveled, &bevel)
}
