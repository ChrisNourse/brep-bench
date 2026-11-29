//! A spherical sector: the part of a ball of radius 5 centered on the origin that lies inside the
//! cone with its apex at the origin, about the z axis, opening upward with half angle α, cos α =
//! 3/5 (about 53.13°). The cone's side meets the ball in the circle of radius 4 at z = 3, the
//! sector's rim. Chamfer the rim with two distances: 2 down the cone and 1 on the ball.
use crate::blends::*;
use crate::prelude::*;
use crate::scene::Piece;

pub fn build(s: &mut Scene) -> Built {
    // The cone's side from the apex out to the rim, and the ball over
    // it up to its pole.
    let arc = Piece::Arc {
        center: [0.0, 0.0],
        clockwise: false,
    };
    let sector = setup(s.outlined(
        [0.0; 3],
        upright(),
        [0.0, 0.0],
        &[
            (Piece::Line, [4.0, 3.0]),
            (arc, [0.0, 5.0]),
            (Piece::Line, [0.0, 0.0]),
        ],
    ))?;
    let rim = pick(&sector, |_, m, _| near(m.z, 3.0) && near(rho(m), 4.0));
    chamfered_by_ball(&sector, &rim, (Point3::ZERO, 5.0), 2.0, 1.0)
}
