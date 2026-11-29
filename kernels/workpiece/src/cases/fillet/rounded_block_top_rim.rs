//! A block 20 by 12 by 5, from (−10, −6, 0) to (10, 6, 5), with its four vertical edges rounded to
//! radius 3: the rectangle with its corners rounded to radius 3, extruded 5 up the z axis. Round
//! the rim of its top face to radius 1.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let block = block(s, [-10.0, -6.0, 0.0], [10.0, 6.0, 5.0])?;
    let upright = pick(&block, |a, _, b| !near(a.z, b.z));
    let rounded = blended(&block, &upright, &round(3.0), true)?;
    let rim = pick(&rounded, |a, m, b| {
        near(a.z, 5.0) && near(m.z, 5.0) && near(b.z, 5.0)
    });
    blended(&rounded, &rim, &round(1.0), true)
}
