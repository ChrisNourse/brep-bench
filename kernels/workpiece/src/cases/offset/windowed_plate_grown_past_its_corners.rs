//! The plate from (−20, −15, 0) to (20, 15, 4) with a window cut right through it along z: the
//! rectangle from (−10, −7) to (10, 7) with its four corners rounded to radius 2. Grow it by 3,
//! more than the corners' radius but less than half the window's width: the solid of every point
//! within 3 of the plate.
use crate::offsets::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let plate = block(s, [-20.0, -15.0, 0.0], [20.0, 15.0, 4.0])?;
    let window = block(s, [-10.0, -7.0, -1.0], [10.0, 7.0, 5.0])?;
    let cut = apply(Op::Cut, &plate, &window)?;
    // The window's corners: its four vertical edges.
    let corners = pick(&cut, |a, _, b| {
        near(a.x, b.x) && near(a.y, b.y) && a.x.abs() < 11.0 && a.y.abs() < 8.0
    });
    grown(&blended(&cut, &corners, &round(2.0), false)?, 3.0)
}
