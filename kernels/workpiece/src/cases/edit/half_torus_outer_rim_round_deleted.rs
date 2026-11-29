//! The half of the ring torus about the z axis whose tube has radius 2 about the circle of radius 6
//! that lies above the plane z = 0: its flat face the ring 4 ≤ r ≤ 8 at z = 0. Its outer rim, the
//! circle of radius 8 at z = 0, rounded to radius 1/2: a piece of a torus whose tube has radius 1/2
//! about the circle of radius 6 + √2 at z = 1/2, tangent to the flat and to the half torus.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let ring = torus(s, 6.0, 2.0, 0.0)?;
    let below = block(s, [-9.0, -9.0, -3.0], [9.0, 9.0, 0.0])?;
    let half = apply(Op::Cut, &ring, &below)?;
    let rim = pick(&half, |_, m, _| near(m.z, 0.0) && near(radius(m), 8.0));
    let rounded = blended(&half, &rim, &round(0.5), true)?;
    let kept = faces_at(&rounded, |p| on_tube(p, 6.0, 0.0, 2.0) || near(p.z, 0.0));
    deleted(&rounded, &others(&rounded, &kept))
}
