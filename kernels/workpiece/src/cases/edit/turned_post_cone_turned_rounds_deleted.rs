//! A turned post on the z axis: the cylinder of radius 5 from z = 0 to z = 6, and on it the cone
//! frustum from radius 5 at z = 6 to radius 2 at z = 10, made as one solid. Its shoulder, the circle
//! of radius 5 at z = 6 where the cylinder and the cone meet, is rounded to radius 1: the round is a
//! piece of a torus tangent to the cylinder and to the cone.
//!
//! Here the cone frustum is made turned by 1.0 radians about the z axis before the two are joined,
//! so the shoulder is two edges and its round two faces; both are deleted.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let post = rod(s, 2, [0.0, 0.0], 0.0, 6.0, 5.0, 0.0)?;
    let cone = frustum(s, (5.0, 6.0), (2.0, 10.0), 1.0)?;
    let both = apply(Op::Union, &post, &cone)?;
    let shoulder = pick(&both, |_, m, _| near(m.z, 6.0) && near(radius(m), 5.0));
    let rounded = blended(&both, &shoulder, &round(1.0), true)?;
    let kept = faces_at(&rounded, |p| {
        near(radius(p), 5.0)
            || on_cone(p, (5.0, 6.0), (2.0, 10.0))
            || near(p.z, 0.0)
            || near(p.z, 10.0)
    });
    deleted(&rounded, &others(&rounded, &kept))
}
