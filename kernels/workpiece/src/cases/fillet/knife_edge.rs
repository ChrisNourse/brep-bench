//! A wedge 6 high, from z = 0 to z = 6, on the triangle (0, 0), (10, 0), (10, 10 tan 5°): its edge
//! along the z axis is a knife edge where two faces meet at 5°. Round that edge with a fillet of
//! radius 0.1.
use crate::blends::*;
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    let tip = 10.0 * 5f64.to_radians().tan();
    let wedge = prism(
        polygon(&[[0.0, 0.0], [10.0, 0.0], [10.0, tip]]),
        0.0,
        6.0,
        30.0,
    )?;
    let edge = pick(&wedge, |_, m, _| near(m.x, 0.0) && near(m.y, 0.0));
    blended(&wedge, &edge, &round(0.1), true)
}
