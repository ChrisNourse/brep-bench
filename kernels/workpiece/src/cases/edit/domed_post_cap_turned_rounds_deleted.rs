//! A post on the z axis: the cylinder of radius 4 from z = 0 to z = 6, capped by the part above z =
//! 6 of the ball of radius 5 about (0, 0, 3), which meets the cylinder's top circle; made as one
//! solid. The rim where the cylinder and the dome meet, the circle of radius 4 at z = 6, is rounded
//! to radius 1: the round is a piece of a torus tangent to the cylinder and to the ball.
//!
//! Here the dome is made turned by 1.5 radians about the z axis before the two are joined, so the
//! rim where they meet is two edges and its round two faces; both are deleted.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let post = rod(s, 2, [0.0, 0.0], 0.0, 6.0, 4.0, 0.0)?;
    let ball = ball(s, [0.0, 0.0, 3.0], 5.0, rotation_z(1.5))?;
    let below = block(s, [-6.0, -6.0, -3.0], [6.0, 6.0, 6.0])?;
    let dome = apply(Op::Cut, &ball, &below)?;
    let domed = apply(Op::Union, &post, &dome)?;
    let rim = pick(&domed, |_, m, _| near(m.z, 6.0) && near(radius(m), 4.0));
    let rounded = blended(&domed, &rim, &round(1.0), true)?;
    // The round: neither on the cylinder nor on the ball, nor the bottom.
    let kept = faces_at(&rounded, |p| {
        near(radius(p), 4.0) || near(p.distance(Point3::new(0.0, 0.0, 3.0)), 5.0) || near(p.z, 0.0)
    });
    deleted(&rounded, &others(&rounded, &kept))
}
