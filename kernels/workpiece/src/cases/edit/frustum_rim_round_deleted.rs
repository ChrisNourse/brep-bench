//! A cone frustum on the z axis, its base the disk of radius 6 at z = 0 and its top the disk of
//! radius 3 at z = 6, with its top rim rounded to radius 1: the round is a piece of a torus whose
//! tube has radius 1 about the circle of radius (7 − √5)/2 at z = 5, tangent to the top and to the
//! cone.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let cone = frustum(s, (6.0, 0.0), (3.0, 6.0), 0.0)?;
    let rim = pick(&cone, |_, m, _| near(m.z, 6.0) && near(radius(m), 3.0));
    let rounded = blended(&cone, &rim, &round(1.0), true)?;
    let kept = faces_at(&rounded, |p| {
        on_cone(p, (6.0, 0.0), (3.0, 6.0)) || near(p.z, 0.0) || near(p.z, 6.0)
    });
    deleted(&rounded, &others(&rounded, &kept))
}
