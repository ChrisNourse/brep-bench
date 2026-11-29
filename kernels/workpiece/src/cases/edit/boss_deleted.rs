//! A plate, the cylinder of radius 8 on the z axis from z = −4 to z = 0, with a boss standing on it,
//! the cylinder of radius 3 from z = 0 to z = 8.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let plate = rod(s, 2, [0.0, 0.0], -4.0, 0.0, 8.0, 0.0)?;
    let boss = rod(s, 2, [0.0, 0.0], 0.0, 8.0, 3.0, 0.0)?;
    let bossed = apply(Op::Union, &plate, &boss)?;
    // The boss's side and its top.
    let faces = faces_at(&bossed, |p| {
        p.z > -1e-6 && (near(radius(p), 3.0) || near(p.z, 8.0))
    });
    deleted(&bossed, &faces)
}
