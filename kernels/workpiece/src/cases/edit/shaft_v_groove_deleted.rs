//! A shaft, the cylinder of radius 5 about the z axis from z = 0 to z = 20, with a V-groove turned
//! into it: everything farther from the axis than 3 + |z − 10| cut away, so the groove's two faces
//! are cones meeting at radius 3 at z = 10, the lower running out to the shaft at z = 8 and the upper
//! at z = 12.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let shaft = rod(s, 2, [0.0, 0.0], 0.0, 20.0, 5.0, 0.0)?;
    let vee = turned_z(s, &[[3.0, 10.0], [7.0, 6.0], [7.0, 14.0]], 0.0)?;
    let grooved = apply(Op::Cut, &shaft, &vee)?;
    let groove = faces_at(&grooved, |p| near(radius(p), 3.0 + (p.z - 10.0).abs()));
    deleted(&grooved, &groove)
}
