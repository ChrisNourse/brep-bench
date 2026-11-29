//! A solid duct running along the y axis from y = 0 to y = 40, with a square at its start and a
//! diamond at its end, each side a twisted ruled face.
use crate::prelude::*;
use workpiece_core::math::Point2;
use workpiece_core::world::topo::Curve3;
use workpiece_shape::swept::{Outline, polygon, swept};

pub fn build(_: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    let square = |h: f64| {
        [
            Point2::new(-h, -h),
            Point2::new(h, -h),
            Point2::new(h, h),
            Point2::new(-h, h),
        ]
    };
    let path = Curve3::line(Point3::ZERO, Point3::new(0.0, 40.0, 0.0))
        .map_err(|e| Grade::Crashed(format!("setup: {e}")))?;
    let from = square(10.0);
    let to = [
        Point2::new(0.0, -12.0),
        Point2::new(12.0, 0.0),
        Point2::new(0.0, 12.0),
        Point2::new(-12.0, 0.0),
    ];
    let (sides, _) = polygon(&from);
    let at = |f: f64| {
        let corners: Vec<Point2> = (0..4).map(|k| from[k].lerp(to[k], f)).collect();
        polygon(&corners).1
    };
    done(swept(
        "sweep",
        &Outline { sides, at: &at },
        &path,
        (0.0, 1.0),
        Point3::Z,
        60.0,
    ))
}
