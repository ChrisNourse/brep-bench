//! A box from the origin to (20, 16, 12) with every edge rounded to radius 2: twelve quarter
//! cylinders, one along each edge about a line 2 inside it, and eight eighths of a ball of radius 2,
//! one at each corner about the point 2 inside it along each axis. Its six flat faces are left as
//! rectangles 4 shorter each way.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let box_ = block(s, [0.0; 3], [20.0, 16.0, 12.0])?;
    let rounded = blended(&box_, &pick(&box_, |_, _, _| true), &round(2.0), true)?;
    // The six flats, and every face but those.
    let flats = faces_at(&rounded, |p| {
        near(p.x, 0.0)
            || near(p.x, 20.0)
            || near(p.y, 0.0)
            || near(p.y, 16.0)
            || near(p.z, 0.0)
            || near(p.z, 12.0)
    });
    deleted(&rounded, &others(&rounded, &flats))
}
