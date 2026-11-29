//! A ball of radius 5 about the origin with its top cut flat: everything above z = 3 cut away,
//! leaving a flat disc of radius 4 at z = 3.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let whole = ball(s, [0.0; 3], 5.0, ID)?;
    let above = block(s, [-6.0, -6.0, 3.0], [6.0, 6.0, 6.0])?;
    let cut = apply(Op::Cut, &whole, &above)?;
    let flat = faces_at(&cut, |p| near(p.z, 3.0));
    deleted(&cut, &flat)
}
