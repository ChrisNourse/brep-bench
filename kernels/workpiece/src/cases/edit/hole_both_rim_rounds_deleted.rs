//! A block, the box from the origin to (20, 10, 10), drilled through from top to bottom by a hole of
//! radius 2 about the vertical line x = 10, y = 5, with both of the hole's rims rounded to radius 1:
//! at the top a quarter of a torus whose tube has radius 1 about the circle of radius 3 at z = 9, and
//! at the bottom its mirror image about the circle of radius 3 at z = 1, each centered on the hole's
//! axis and tangent to its face and to the hole's wall.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let block = block(s, [0.0; 3], [20.0, 10.0, 10.0])?;
    let hole = rod(s, 2, [10.0, 5.0], -1.0, 11.0, 2.0, 0.0)?;
    let drilled = apply(Op::Cut, &block, &hole)?;
    let from_axis = |p: Point3| libm::hypot(p.x - 10.0, p.y - 5.0);
    let rims = pick(&drilled, |_, m, _| {
        (near(m.z, 10.0) || near(m.z, 0.0)) && near(from_axis(m), 2.0)
    });
    let rounded = blended(&drilled, &rims, &round(1.0), true)?;
    let rounds = faces_at(&rounded, |p| {
        let r = from_axis(p) - 3.0;
        near(libm::hypot(r, p.z - 9.0), 1.0) || near(libm::hypot(r, p.z - 1.0), 1.0)
    });
    deleted(&rounded, &rounds)
}
