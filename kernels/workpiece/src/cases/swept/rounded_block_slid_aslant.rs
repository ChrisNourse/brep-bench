//! The solid a rounded block fills as it slides along a straight line without turning.
use crate::sweeps::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    // No sweep of a solid. The rounded block is everything within 1 of
    // the box from (1, 1, 1) to (9, 5, 3), so what it passes through is
    // everything within 1 of what that box does: the box where it starts
    // and what its faces that lead slide through (as `box-slid-aslant`'s),
    // grown by 1 with the kernel's offset.
    let by = Point3::new(8.0, 5.0, 3.0);
    let axes = [Point3::X, Point3::Y, Point3::Z];
    let faces = box_faces(Point3::new(5.0, 3.0, 2.0), axes, [4.0, 2.0, 1.0]);
    let core = apply(
        Op::Union,
        &block(s, [1.0; 3], [9.0, 5.0, 3.0])?,
        &led(&faces, by)?,
    )?;
    kernel(thickened(&core, 1.0, None, false))
}
