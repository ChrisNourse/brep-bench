//! A cylinder of radius 5 on the z axis, from z = 0 to z = 10. Chamfer the circular edge around its
//! top face with the same distance 5 on both faces, the cylinder's own radius: 5 in from the rim
//! across the top and 5 down the side.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let post = rod(s, 2, [0.0, 0.0], 0.0, 10.0, 5.0, 0.0)?;
    let rim = pick(&post, |_, m, _| {
        near(m.z, 10.0) && near(libm::hypot(m.x, m.y), 5.0)
    });
    let shape = flat(5.0, 5.0);
    blended(&post, &rim, &shape, true)
}
