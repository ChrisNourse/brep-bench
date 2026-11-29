//! A tube about the z axis from z = 0 to z = 20, outer radius 10, its bore of radius 4, with a ring
//! groove turned into the bore: everything inside radius 6 from z = 8 to z = 12 cut away. The groove
//! has three faces, a floor (the cylinder of radius 6) and two walls (the flat rings from radius 4 to
//! 6 at z = 8 and z = 12).
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let tube = turned_z(
        s,
        &[[4.0, 0.0], [10.0, 0.0], [10.0, 20.0], [4.0, 20.0]],
        0.0,
    )?;
    let ring = rod(s, 2, [0.0, 0.0], 8.0, 12.0, 6.0, 0.0)?;
    let grooved = apply(Op::Cut, &tube, &ring)?;
    let groove = faces_at(&grooved, |p| {
        p.z > 8.0 - 1e-6
            && p.z < 12.0 + 1e-6
            && (near(radius(p), 6.0) || near(p.z, 8.0) || near(p.z, 12.0))
    });
    deleted(&grooved, &groove)
}
