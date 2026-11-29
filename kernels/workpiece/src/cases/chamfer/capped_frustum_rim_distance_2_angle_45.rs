//! A frustum on the z axis, widening upward from the disk of radius 2 at z = 0 to radius 4 at z =
//! 3, capped by the part of the ball of radius 5 about the origin above z = 3: the ball meets the
//! frustum's cone in its rim, the circle of radius 4 at z = 3, at about 70.5°, a convex edge.
use crate::blends::*;
use crate::prelude::*;
use crate::scene::Piece;

pub fn build(s: &mut Scene) -> Built {
    // The frustum's side from (2, 0) up to the rim (4, 3), and the
    // ball over it up to its pole.
    let arc = Piece::Arc {
        center: [0.0, 0.0],
        clockwise: false,
    };
    let capped = setup(s.outlined(
        [0.0; 3],
        upright(),
        [0.0, 0.0],
        &[
            (Piece::Line, [2.0, 0.0]),
            (Piece::Line, [4.0, 3.0]),
            (arc, [0.0, 5.0]),
            (Piece::Line, [0.0, 0.0]),
        ],
    ))?;
    let rim = pick(&capped, |_, m, _| near(m.z, 3.0) && near(rho(m), 4.0));
    // 2 down the cone, then at 45° to it, toward the axis, to the ball.
    angled_off_ball(&capped, &rim, (Point3::ZERO, 5.0), 2.0, 45.0)
}
