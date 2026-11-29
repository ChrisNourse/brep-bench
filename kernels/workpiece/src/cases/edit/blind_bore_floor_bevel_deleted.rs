//! A block, the box from (−10, −10, 0) to (10, 10, 10), with a blind bore of radius 4 about the z
//! axis sunk from its top down to a floor at z = 4; but the concave edge where the floor meets the
//! bore's wall is beveled: the wall stops at z = 5 and a cone runs from there down and in to the
//! floor, now the disk of radius 3 at z = 4. The cutter is the cylinder of radius 4 from z = 5 up
//! through the top joined to the frustum from radius 3 at z = 4 to radius 4 at z = 5.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let block = block(s, [-10.0, -10.0, 0.0], [10.0, 10.0, 10.0])?;
    let bore = rod(s, 2, [0.0, 0.0], 5.0, 11.0, 4.0, 0.0)?;
    let bevel = frustum(s, (3.0, 4.0), (4.0, 5.0), 0.0)?;
    let cutter = apply(Op::Union, &bore, &bevel)?;
    let bored = apply(Op::Cut, &block, &cutter)?;
    let cone = faces_at(&bored, |p| {
        on_cone(p, (3.0, 4.0), (4.0, 5.0)) && p.z > 4.0 - 1e-6 && p.z < 5.0 + 1e-6
    });
    deleted(&bored, &cone)
}
