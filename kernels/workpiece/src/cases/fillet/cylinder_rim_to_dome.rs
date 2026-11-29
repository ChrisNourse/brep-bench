//! A cylinder of radius 5 on the z axis, from z = 0 to z = 10. Round the circular edge around its
//! top face to radius 5, the cylinder's own radius.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let post = rod(s, 2, [0.0, 0.0], 0.0, 10.0, 5.0, 0.0)?;
    let rim = pick(&post, |_, m, _| {
        near(m.z, 10.0) && near(libm::hypot(m.x, m.y), 5.0)
    });
    let shape = round(5.0);
    blended(&post, &rim, &shape, true)
}
