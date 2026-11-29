//! The block from (−20, −15, 0) to (20, 15, 10) with a pocket cut down into its top: the rectangle
//! from (−10, −7) to (10, 7), its four corners rounded to radius 2, from the top down to a flat
//! floor at z = 4. Grow it by 3, more than the pocket's corner radius: the solid of every point
//! within 3 of the pocketed block.
use crate::offsets::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let whole = block(s, [-20.0, -15.0, 0.0], [20.0, 15.0, 10.0])?;
    let pocket = block(s, [-10.0, -7.0, 4.0], [10.0, 7.0, 11.0])?;
    let cut = apply(Op::Cut, &whole, &pocket)?;
    // The pocket's corners: its four vertical edges.
    let corners = pick(&cut, |a, _, b| {
        near(a.x, b.x) && near(a.y, b.y) && a.x.abs() < 11.0 && a.y.abs() < 8.0
    });
    grown(&blended(&cut, &corners, &round(2.0), false)?, 3.0)
}
