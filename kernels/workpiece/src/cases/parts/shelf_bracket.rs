//! An L-shaped plate bracket, 10 thick: its outline lies in the xz plane and is extruded from y =
//! −5 to y = 5. In the xz plane (the first number is x and the second z), the outline runs:
use crate::prelude::*;
use workpiece_core::math::Point2;

pub fn build(_: &mut Scene) -> Built {
    // Pushed along y with z up: the section's x is then
    // against the world's.
    let p = |x: f64, z: f64| Point2::new(-x, z);
    let mut outline = hand::Sided::default();
    outline.line(p(0.0, 0.0), p(20.0, 0.0));
    outline.line(p(20.0, 0.0), p(20.0, 92.0));
    outline.arc(p(28.0, 92.0), 8.0, Point2::X, Point2::Y);
    outline.line(p(28.0, 100.0), p(100.0, 100.0));
    outline.line(p(100.0, 100.0), p(100.0, 120.0));
    outline.line(p(100.0, 120.0), p(0.0, 120.0));
    outline.line(p(0.0, 120.0), p(0.0, 0.0));
    let points = outline.points;
    carried(
        &outline.sides,
        &|_| points.clone(),
        Point3::new(0.0, -5.0, 0.0),
        Point3::new(0.0, 5.0, 0.0),
        Point3::Z,
        200.0,
    )
}
