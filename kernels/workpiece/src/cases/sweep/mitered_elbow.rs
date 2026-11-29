//! A square bar swept along a path with one sharp corner, mitered there.
use crate::prelude::*;
use workpiece_core::math::Point2;
use workpiece_shape::swept::{polygon, swept_runs};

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
    let (sides, points) = polygon(&square(5.0));
    let corners = [
        Point3::ZERO,
        Point3::new(40.0, 0.0, 0.0),
        Point3::new(20.0, 20.0 * 3f64.sqrt(), 0.0),
    ];
    done(swept_runs(
        "sweep",
        &sides,
        &points,
        &corners,
        false,
        Point3::Z,
        80.0,
    ))
}
