//! A cone frustum about the z axis, of radius 6 at z = 0 narrowing to radius 3 at z = 20 (radius 6 −
//! 3z/20 at height z), with a ring groove turned into it: everything outside radius 4 from z = 8 to
//! z = 12 cut away. The groove has three faces, a floor (the cylinder of radius 4) and two walls (the
//! flat rings at z = 8, out to radius 4.8, and at z = 12, out to radius 4.2).
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let cone = frustum(s, (6.0, 0.0), (3.0, 20.0), 0.0)?;
    let ring = turned_z(s, &[[4.0, 8.0], [7.0, 8.0], [7.0, 12.0], [4.0, 12.0]], 0.0)?;
    let grooved = apply(Op::Cut, &cone, &ring)?;
    let groove = faces_at(&grooved, |p| {
        p.z > 8.0 - 1e-6 && p.z < 12.0 + 1e-6 && !on_cone(p, (6.0, 0.0), (3.0, 20.0))
            || near(p.z, 8.0)
            || near(p.z, 12.0)
    });
    deleted(&grooved, &groove)
}
