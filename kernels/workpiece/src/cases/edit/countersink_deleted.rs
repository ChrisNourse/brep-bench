//! A block, the box from the origin to (20, 10, 10), drilled right through along z by a hole of
//! radius 2 whose axis is the vertical line through (10, 5), and countersunk at the top: the cone
//! about the same axis from radius 2 at z = 8 to radius 4 at z = 10 is cut away, so the hole's mouth
//! in the top is a circle of radius 4 and the hole's wall stops at z = 8.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let block = block(s, [0.0; 3], [20.0, 10.0, 10.0])?;
    let hole = rod(s, 2, [10.0, 5.0], -1.0, 11.0, 2.0, 0.0)?;
    // The cone r = z − 6 about the hole's axis, run on above the top.
    let sink = turned_about(
        s,
        [10.0, 5.0],
        &[[0.0, 8.0], [2.0, 8.0], [5.0, 11.0], [0.0, 11.0]],
        0.0,
    )?;
    let drilled = apply(Op::Cut, &block, &hole)?;
    let sunk = apply(Op::Cut, &drilled, &sink)?;
    let cone = faces_at(&sunk, |p| {
        near(libm::hypot(p.x - 10.0, p.y - 5.0), p.z - 6.0) && p.z > 8.0 - 1e-6
    });
    deleted(&sunk, &cone)
}
