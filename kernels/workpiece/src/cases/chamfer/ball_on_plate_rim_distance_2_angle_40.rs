//! A plate, the cylinder of radius 8 on the z axis from z = −6 to z = 0, with a ball of radius 5
//! centered on the origin standing in it: the ball's upper half rises from the plate's top face.
//! The ball meets that face in the circle of radius 5 at z = 0, a concave edge. Chamfer it by a
//! distance and an angle: 2 out from the edge on the plate's top, the chamfer making 40° with the
//! plate. A concave chamfer adds material: it fills the groove between the plate and the ball.
use crate::blends::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let plate = rod(s, 2, [0.0, 0.0], -6.0, 0.0, 8.0, 0.0)?;
    let ball = ball(s, [0.0; 3], 5.0, ID)?;
    let both = apply(Op::Union, &plate, &ball)?;
    let edge = pick(&both, |_, m, _| near(m.z, 0.0) && near(rho(m), 5.0));
    // 2 out across the plate, then rising at 40° to it back to the ball.
    angled_off_ball(&both, &edge, (Point3::ZERO, 5.0), 2.0, 40.0)
}
