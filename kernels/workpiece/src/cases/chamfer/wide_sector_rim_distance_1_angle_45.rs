//! A wide spherical sector: the part of a ball of radius 5 centered on the origin that lies inside
//! the cone with its apex at the origin, about the z axis, opening upward with half angle α, cos α
//! = 5/13 (about 67.38°). The cone's side meets the ball in the circle of radius 60/13 at z =
//! 25/13, the sector's rim. Chamfer the rim by a distance and an angle: 1 down the cone from the
//! rim, the chamfer making 45° with the cone's side.
use crate::blends::*;
use crate::prelude::*;
use crate::scene::Piece;

pub fn build(s: &mut Scene) -> Built {
    // The cone's side from the apex out to the rim, and the ball over
    // it up to its pole.
    let rim = [60.0 / 13.0, 25.0 / 13.0];
    let arc = Piece::Arc {
        center: [0.0, 0.0],
        clockwise: false,
    };
    let sector = setup(s.outlined(
        [0.0; 3],
        upright(),
        [0.0, 0.0],
        &[
            (Piece::Line, rim),
            (arc, [0.0, 5.0]),
            (Piece::Line, [0.0, 0.0]),
        ],
    ))?;
    let edge = pick(&sector, |_, m, _| near(m.z, rim[1]) && near(rho(m), rim[0]));
    // 1.0 down the cone, then at 45.0° to it, toward the axis, to the ball.
    angled_off_ball(&sector, &edge, (Point3::ZERO, 5.0), 1.0, 45.0)
}
