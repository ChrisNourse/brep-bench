//! A post, the cylinder of radius 3 on the z axis from z = 0 to z = 10, joined to a ball of radius
//! 5 centered at (0, 0, 10). The post's side meets the ball in the circle of radius 3 at z = 6, a
//! concave edge. Chamfer that edge with two distances: 2 down the post and 1 on the ball. A concave
//! chamfer adds material: it fills the groove between the post and the ball.
use crate::blends::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let post = rod(s, 2, [0.0, 0.0], 0.0, 10.0, 3.0, 0.0)?;
    let ball = ball(s, [0.0, 0.0, 10.0], 5.0, ID)?;
    let both = apply(Op::Union, &post, &ball)?;
    let edge = pick(&both, |_, m, _| near(m.z, 6.0) && near(rho(m), 3.0));
    chamfered_by_ball(&both, &edge, (Point3::new(0.0, 0.0, 10.0), 5.0), 2.0, 1.0)
}
