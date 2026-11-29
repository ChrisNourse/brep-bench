//! A ball of radius 5 centered on the origin, with a hole of radius 2 bored right through it along
//! the z axis. The bore meets the ball in two circles of radius 2, at z = ±√21. Chamfer the upper
//! one with two distances: 2√21 down the bore, its whole length, and 1 on the ball.
use crate::blends::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let ball = ball(s, [0.0; 3], 5.0, ID)?;
    let bore = rod(s, 2, [0.0, 0.0], -6.0, 6.0, 2.0, 0.0)?;
    let bored = apply(Op::Cut, &ball, &bore)?;
    let rim = pick(&bored, |_, m, _| {
        near(m.z, 21f64.sqrt()) && near(rho(m), 2.0)
    });
    chamfered_by_ball(&bored, &rim, (Point3::ZERO, 5.0), 2.0 * 21f64.sqrt(), 1.0)
}
