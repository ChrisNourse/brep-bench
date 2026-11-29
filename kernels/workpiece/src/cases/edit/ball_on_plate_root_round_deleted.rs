//! A plate, the disk of radius 8 about the z axis from z = −2 to z = 0, and on it the ball of radius
//! 3 about (0, 0, 1), joined to it: the ball stands up out of the plate's top through the circle of
//! radius √8 at z = 0. The concave edge where the plate's top meets the ball is rounded to radius 1:
//! the round is a piece of a torus whose tube has radius 1 about the circle of radius 4 at z = 1,
//! tangent to the top and to the ball.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let plate = rod(s, 2, [0.0, 0.0], -2.0, 0.0, 8.0, 0.0)?;
    let ball = ball(s, [0.0, 0.0, 1.0], 3.0, ID)?;
    let both = apply(Op::Union, &plate, &ball)?;
    let root = pick(&both, |a, m, b| {
        [a, m, b]
            .iter()
            .all(|p| near(p.z, 0.0) && near(radius(*p), 8f64.sqrt()))
    });
    let rounded = blended(&both, &root, &round(1.0), true)?;
    let fillet = faces_at(&rounded, |p| on_tube(p, 4.0, 1.0, 1.0));
    deleted(&rounded, &fillet)
}
