//! The upper half of a ball of radius 5 centered on the origin, z ≥ 0. Chamfer the circle where its
//! flat face z = 0 meets the ball by a distance and an angle: 1 in from the rim on the flat face,
//! the chamfer making 45° with the flat face.
use crate::blends::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let far = 100.0;
    let ball = ball(s, [0.0; 3], 5.0, ID)?;
    let below = block(s, [-far, -far, -far], [far, far, 0.0])?;
    let half = apply(Op::Cut, &ball, &below)?;
    let rim = pick(&half, |_, m, _| near(m.z, 0.0) && near(rho(m), 5.0));
    // 1 in across the flat face, then rising at 45° to it to the ball.
    angled_off_ball(&half, &rim, (Point3::ZERO, 5.0), 1.0, 45.0)
}
