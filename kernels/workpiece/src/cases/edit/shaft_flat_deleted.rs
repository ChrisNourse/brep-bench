//! A shaft, the cylinder of radius 5 about the z axis from z = 0 to z = 20, with a flat milled along
//! its whole length: everything with y < −4 cut away. The flat is one face, the strip of the plane y
//! = −4 from x = −3 to x = 3, running from one end of the shaft to the other.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let shaft = rod(s, 2, [0.0, 0.0], 0.0, 20.0, 5.0, 0.0)?;
    let side = block(s, [-6.0, -6.0, -1.0], [6.0, -4.0, 21.0])?;
    let milled = apply(Op::Cut, &shaft, &side)?;
    let flat = faces_at(&milled, |p| near(p.y, -4.0));
    deleted(&milled, &flat)
}
