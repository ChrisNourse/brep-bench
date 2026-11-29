//! A shaft, the cylinder of radius 5 about the z axis from z = 0 to z = 20, with a ring groove turned
//! into it: everything between radius 4 and 5 from z = 8 to z = 12 cut away. The groove has three
//! faces, a floor (the cylinder of radius 4) and two walls (the flat rings at z = 8 and z = 12).
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let shaft = rod(s, 2, [0.0, 0.0], 0.0, 20.0, 5.0, 0.0)?;
    let ring = turned_z(s, &[[4.0, 8.0], [6.0, 8.0], [6.0, 12.0], [4.0, 12.0]], 0.0)?;
    let grooved = apply(Op::Cut, &shaft, &ring)?;
    let groove = faces_at(&grooved, |p| {
        p.z > 8.0 - 1e-6
            && p.z < 12.0 + 1e-6
            && (near(radius(p), 4.0) || near(p.z, 8.0) || near(p.z, 12.0))
    });
    deleted(&grooved, &groove)
}
