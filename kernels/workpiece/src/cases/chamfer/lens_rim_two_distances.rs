//! The lens common to two balls of radius 5, one centered at (0, 0, 3) and one at (0, 0, −3). Its
//! upper face is part of the ball about (0, 0, −3) and its lower face part of the ball about (0, 0,
//! 3); they meet in its rim, the circle of radius 4 at z = 0. Chamfer the rim with two distances: 2
//! on the upper face and 1 on the lower.
use crate::blends::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let upper = ball(s, [0.0, 0.0, 3.0], 5.0, ID)?;
    let lower = ball(s, [0.0, 0.0, -3.0], 5.0, ID)?;
    let lens = apply(Op::Intersect, &upper, &lower)?;
    let rim = pick(&lens, |_, m, _| near(m.z, 0.0) && near(rho(m), 4.0));
    // 2 on the upper face, the ball about (0, 0, −3), and 1 on the
    // lower.
    chamfered_by_ball(&lens, &rim, (Point3::new(0.0, 0.0, -3.0), 5.0), 1.0, 2.0)
}
