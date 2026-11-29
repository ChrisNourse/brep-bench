//! A cone frustum on the z axis, its base the disk of radius 6 at z = 0, its side the cone 2r + z =
//! 12, cut off at z = 6 where its top would be the disk of radius 3; but its top rim is beveled: the
//! side stops at z = 5 (radius 3.5), and a steeper cone runs from there to the top, the disk of
//! radius 2 at z = 6. That is the frustum from radius 6 at z = 0 to 3.5 at z = 5 joined to the
//! frustum from radius 3.5 at z = 5 to 2 at z = 6.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let lower = frustum(s, (6.0, 0.0), (3.5, 5.0), 0.0)?;
    let upper = frustum(s, (3.5, 5.0), (2.0, 6.0), 0.0)?;
    let beveled = apply(Op::Union, &lower, &upper)?;
    let bevel = faces_at(&beveled, |p| {
        on_cone(p, (3.5, 5.0), (2.0, 6.0)) && p.z > 5.0 - 1e-6
    });
    deleted(&beveled, &bevel)
}
