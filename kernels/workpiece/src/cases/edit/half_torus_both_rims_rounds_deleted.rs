//! The half of the ring torus about the z axis whose tube has radius 2 about the circle of radius 6
//! that lies above the plane z = 0: its flat face the ring 4 ≤ r ≤ 8 at z = 0. Both its rims rounded
//! to radius 1/2: the outer, the circle of radius 8 at z = 0, by a piece of a torus whose tube has
//! radius 1/2 about the circle of radius 6 + √2 at z = 1/2, and the inner, the circle of radius 4, by
//! one about the circle of radius 6 − √2 at z = 1/2, each tangent to the flat and to the half torus.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let ring = torus(s, 6.0, 2.0, 0.0)?;
    let below = block(s, [-9.0, -9.0, -3.0], [9.0, 9.0, 0.0])?;
    let half = apply(Op::Cut, &ring, &below)?;
    let rims = pick(&half, |_, m, _| near(m.z, 0.0));
    let rounded = blended(&half, &rims, &round(0.5), true)?;
    let kept = faces_at(&rounded, |p| on_tube(p, 6.0, 0.0, 2.0) || near(p.z, 0.0));
    deleted(&rounded, &others(&rounded, &kept))
}
