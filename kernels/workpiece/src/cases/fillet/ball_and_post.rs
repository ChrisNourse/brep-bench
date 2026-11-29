//! A ball of radius 10 centered on the origin, and a post: a cylinder of radius 4 on the z axis
//! from z = 0 to z = 15, joined to the ball into one solid. The post leaves the ball on the circle
//! of radius 4 at z = √84.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let ball = ball(s, [0.0; 3], 10.0, ID)?;
    let post = rod(s, 2, [0.0, 0.0], 0.0, 15.0, 4.0, 0.0)?;
    let both = apply(Op::Union, &ball, &post)?;
    let root = pick(&both, |_, m, _| near(m.z, 84f64.sqrt()));
    blended(&both, &root, &round(2.0), true)
}
