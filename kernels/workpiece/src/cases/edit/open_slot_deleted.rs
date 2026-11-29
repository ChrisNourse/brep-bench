//! A block, the box from the origin to (20, 10, 10), with a slot cut into its side y = 0, top to
//! bottom: 4 wide, from x = 8 to x = 12, running in to y = 5 and closed there by a half cylinder of
//! radius 2 about the vertical line through (10, 5). The slot has three faces: the flats x = 8 and x
//! = 12, and the half cylinder, tangent to both.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let body = block(s, [0.0; 3], [20.0, 10.0, 10.0])?;
    let straight = block(s, [8.0, -1.0, -1.0], [12.0, 5.0, 11.0])?;
    let end = rod(s, 2, [10.0, 5.0], -1.0, 11.0, 2.0, 0.0)?;
    let slot = apply(Op::Union, &straight, &end)?;
    let slotted = apply(Op::Cut, &body, &slot)?;
    let faces = faces_at(&slotted, |p| {
        near(p.x, 8.0) || near(p.x, 12.0) || near(libm::hypot(p.x - 10.0, p.y - 5.0), 2.0)
    });
    deleted(&slotted, &faces)
}
