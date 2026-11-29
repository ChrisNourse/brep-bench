//! A prism from z = 0 to z = 6 on a closed spline: the periodic uniform cubic B-spline whose eight
//! control points, in order round it, are (−10, −5), (0, −7), (10, −5), (12, 4), (4, 7), (0, 3),
//! (−4, 7), (−12, 4). It is a smooth bean 21.6 across, from x = −10.79 to 10.79, dented at the top
//! where the control point (0, 3) pulls it in: there the curve turns the other way, its radius of
//! curvature 2 at the dent's middle, (0, 4.33). Its tightest convex turn has radius of curvature
//! 3.87, at (±10.33, 3).
use crate::blends::*;
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    let bean = prism(periodic_cubic(&BEAN), 0.0, 6.0, 40.0)?;
    let rim = level(&bean, 6.0);
    blended(&bean, &rim, &round(1.0), true)
}
