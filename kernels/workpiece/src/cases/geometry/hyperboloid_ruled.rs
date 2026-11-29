//! The solid bounded by two flat disks and the surface ruled between their rims, the rims turned a
//! quarter turn against each other.
use crate::prelude::*;
use workpiece_core::math::Point2;
use workpiece_shape::swept::circle;

pub fn build(_: &mut Scene) -> Built {
    // Straight from each point of the lower circle to the point
    // a quarter turn on of the upper one.
    let (sides, lower) = circle(Point2::ZERO, 5.0);
    let at = |f: f64| {
        lower
            .iter()
            .map(|(p, w)| (p.lerp(p.perp(), f), *w))
            .collect()
    };
    carried(
        &sides,
        &at,
        Point3::new(0.0, 0.0, -5.0),
        Point3::new(0.0, 0.0, 5.0),
        Point3::Y,
        20.0,
    )
}
