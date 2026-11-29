//! The upper half of a ball of radius 5 centered on the origin, z ≥ 0. Chamfer the circle where its
//! flat face z = 0 meets the ball, with two distances: 5 on the flat face, the whole way to its
//! center, and 1 on the ball.
use crate::blends::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let far = 100.0;
    let ball = ball(s, [0.0; 3], 5.0, ID)?;
    let below = block(s, [-far, -far, -far], [far, far, 0.0])?;
    let half = apply(Op::Cut, &ball, &below)?;
    let rim = pick(&half, |_, m, _| near(m.z, 0.0) && near(rho(m), 5.0));
    chamfered_by_ball(&half, &rim, (Point3::ZERO, 5.0), 5.0, 1.0)
}
