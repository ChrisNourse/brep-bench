//! The prism of `fillet/spline-boss-rim`: from z = 0 to z = 6 on the periodic uniform cubic
//! B-spline whose eight control points, in order round it, are (−10, −5), (0, −7), (10, −5), (12,
//! 4), (4, 7), (0, 3), (−4, 7), (−12, 4), a bean dented at the top. (The curve is eight cubic
//! segments, the i-th the uniform B-spline segment on the control points i to i + 3, counted round
//! the eight.)
use crate::blends::*;
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    let bean = prism(periodic_cubic(&BEAN), 0.0, 6.0, 40.0)?;
    let rim = pick(&bean, |a, m, b| {
        near(a.z, 6.0) && near(m.z, 6.0) && near(b.z, 6.0)
    });
    blended(&bean, &rim, &flat(1.0, 1.0), true)
}
