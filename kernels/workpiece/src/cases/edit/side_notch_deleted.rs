//! A block, the box from the origin to (20, 10, 10), with a half-round notch in its side y = 0: the
//! cylinder of radius 3 about the vertical line through (10, 0) is cut away, top to bottom. The
//! notch's wall is half a cylinder, its two straight edges both in the side y = 0, at x = 7 and x =
//! 13.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let body = block(s, [0.0; 3], [20.0, 10.0, 10.0])?;
    let notch = rod(s, 2, [10.0, 0.0], -1.0, 11.0, 3.0, 0.0)?;
    let notched = apply(Op::Cut, &body, &notch)?;
    let wall = faces_at(&notched, |p| near(libm::hypot(p.x - 10.0, p.y), 3.0));
    deleted(&notched, &wall)
}
