//! A cone frustum about the z axis, of radius 6 at z = 0 narrowing to radius 3 at z = 20 (radius 6 −
//! 3z/20 at height z), with a flat milled along its side: everything with y < −4 cut away. The cone
//! is wider than 4 only below z = 40/3, so the flat runs up from the base and ends where the cone
//! narrows past it, its edge on the cone a hyperbola.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let cone = frustum(s, (6.0, 0.0), (3.0, 20.0), 0.0)?;
    let side = block(s, [-7.0, -7.0, -1.0], [7.0, -4.0, 21.0])?;
    let milled = apply(Op::Cut, &cone, &side)?;
    let flat = faces_at(&milled, |p| near(p.y, -4.0));
    deleted(&milled, &flat)
}
