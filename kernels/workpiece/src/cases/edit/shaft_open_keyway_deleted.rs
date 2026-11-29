//! A shaft, the cylinder of radius 5 about the z axis from z = 0 to z = 20, with an open keyway cut
//! into it: the box −1 ≤ x ≤ 1, y ≤ −3, z ≥ 8 cut away, so the keyway is 2 wide, its floor 3 from the
//! axis, and it runs from z = 8 out through the shaft's top end. It has four faces: its floor (the
//! plane y = −3), its two walls (the planes x = −1 and x = 1) and its end (the plane z = 8).
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let shaft = rod(s, 2, [0.0, 0.0], 0.0, 20.0, 5.0, 0.0)?;
    let key = block(s, [-1.0, -6.0, 8.0], [1.0, -3.0, 21.0])?;
    let keyed = apply(Op::Cut, &shaft, &key)?;
    let keyway = faces_at(&keyed, |p| {
        p.z > 8.0 - 1e-6 && (near(p.y, -3.0) || near(p.x.abs(), 1.0) || near(p.z, 8.0))
    });
    deleted(&keyed, &keyway)
}
