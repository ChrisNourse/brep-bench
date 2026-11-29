//! Two cone frustums on the z axis made as one solid: the first widening from radius 3 at z = 0 to
//! radius 5 at z = 4, the second narrowing from radius 5 at z = 4 to radius 2 at z = 8. Their ridge,
//! the circle of radius 5 at z = 4 where the two cones meet, is rounded to radius 1: the round is a
//! piece of a torus tangent to both cones.
//!
//! Here the second frustum is made turned by 2.0 radians about the z axis before the two are
//! joined, so the ridge is two edges and its round two faces; both are deleted.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let lower = frustum(s, (3.0, 0.0), (5.0, 4.0), 0.0)?;
    let upper = frustum(s, (5.0, 4.0), (2.0, 8.0), 2.0)?;
    let both = apply(Op::Union, &lower, &upper)?;
    let ridge = pick(&both, |_, m, _| near(m.z, 4.0) && near(radius(m), 5.0));
    let rounded = blended(&both, &ridge, &round(1.0), true)?;
    let kept = faces_at(&rounded, |p| {
        on_cone(p, (3.0, 0.0), (5.0, 4.0))
            || on_cone(p, (5.0, 4.0), (2.0, 8.0))
            || near(p.z, 0.0)
            || near(p.z, 8.0)
    });
    deleted(&rounded, &others(&rounded, &kept))
}
