//! A block, the box from the origin to (20, 10, 10), drilled through from top to bottom by a hole of
//! radius 2 about the vertical line x = 10, y = 5. The edge where the hole's wall meets the top, z =
//! 10, is rounded to radius 1: the round is a quarter of a torus whose tube has radius 1 about the
//! circle of radius 3 at z = 9, centered on the hole's axis, tangent to the top along the circle of
//! radius 3 and to the hole's wall along the circle at z = 9.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let block = block(s, [0.0; 3], [20.0, 10.0, 10.0])?;
    let hole = rod(s, 2, [10.0, 5.0], -1.0, 11.0, 2.0, 0.0)?;
    let drilled = apply(Op::Cut, &block, &hole)?;
    let from_axis = |p: Point3| libm::hypot(p.x - 10.0, p.y - 5.0);
    let rim = pick(&drilled, |_, m, _| {
        near(m.z, 10.0) && near(from_axis(m), 2.0)
    });
    let rounded = blended(&drilled, &rim, &round(1.0), true)?;
    let fillet = faces_at(&rounded, |p| {
        near(libm::hypot(from_axis(p) - 3.0, p.z - 9.0), 1.0)
    });
    deleted(&rounded, &fillet)
}
