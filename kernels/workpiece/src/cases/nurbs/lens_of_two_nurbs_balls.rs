//! Two balls of radius 5, centered at (−3, 0, 0) and (3, 0, 0), each bounded by one rational
//! B-spline surface (a NURBS), the standard biquadratic sphere of `geometry/nurbs-sphere` moved to
//! its center: a 9 × 5 net whose first and last rows each collapse to a pole.
use crate::misc::*;
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    let a = nurbs_ball(Point3::new(-3.0, 0.0, 0.0), 5.0)?;
    let b = nurbs_ball(Point3::new(3.0, 0.0, 0.0), 5.0)?;
    apply(Op::Intersect, &a, &b)
}
