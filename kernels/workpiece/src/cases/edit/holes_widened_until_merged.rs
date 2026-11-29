//! A plate, the box from the origin to (40, 30, 8), drilled right through along z by two holes of
//! radius 3, with axes through (15, 15) and (25, 15).
use crate::prelude::*;
use workpiece_shape::faces_offset;

pub fn build(s: &mut Scene) -> Built {
    let plate = block(s, [0.0; 3], [40.0, 30.0, 8.0])?;
    let left = rod(s, 2, [15.0, 15.0], -1.0, 9.0, 3.0, 0.0)?;
    let right = rod(s, 2, [25.0, 15.0], -1.0, 9.0, 3.0, 0.0)?;
    let drilled = apply(Op::Cut, &apply(Op::Cut, &plate, &left)?, &right)?;
    let walls = faces_at(&drilled, |p| {
        near(libm::hypot(p.x - 15.0, p.y - 15.0), 3.0)
            || near(libm::hypot(p.x - 25.0, p.y - 15.0), 3.0)
    });
    // Each wall 3 into the plate, away from its axis.
    done(faces_offset(&drilled, &walls, -3.0))
}
