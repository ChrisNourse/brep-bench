//! A block, the box from the origin to (20, 10, 10), drilled right through along z by a hole of
//! radius 3 whose axis is the vertical line through (10, 5).
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let block = block(s, [0.0; 3], [20.0, 10.0, 10.0])?;
    let hole = rod(s, 2, [10.0, 5.0], -1.0, 11.0, 3.0, 0.0)?;
    let drilled = apply(Op::Cut, &block, &hole)?;
    let wall = faces_at(&drilled, |p| near(libm::hypot(p.x - 10.0, p.y - 5.0), 3.0));
    deleted(&drilled, &wall)
}
