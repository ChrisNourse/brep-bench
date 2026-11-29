//! The part of a ball of radius 5 centered on the origin that lies below the plane z = 3: a ball
//! cut flat above its middle. Its flat face is the disk of radius 4 at z = 3, and it meets the ball
//! in that disk's rim at an angle of about 126.9°, not square. Chamfer the rim with two distances:
//! 2 on the flat face and 1 on the ball.
use crate::blends::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let far = 100.0;
    let ball = ball(s, [0.0; 3], 5.0, ID)?;
    let above = block(s, [-far, -far, 3.0], [far, far, far])?;
    let segment = apply(Op::Cut, &ball, &above)?;
    let rim = pick(&segment, |_, m, _| near(m.z, 3.0) && near(rho(m), 4.0));
    chamfered_by_ball(&segment, &rim, (Point3::ZERO, 5.0), 2.0, 1.0)
}
