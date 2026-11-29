//! A pipe of circular section swept along three edges of a cube, mitered at its two corners.
use crate::prelude::*;
use workpiece_core::math::Point2;
use workpiece_shape::swept::{circle, swept_runs};

pub fn build(_: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    let (sides, points) = circle(Point2::ZERO, 2.0);
    let corners = [
        Point3::ZERO,
        Point3::new(30.0, 0.0, 0.0),
        Point3::new(30.0, 30.0, 0.0),
        Point3::new(30.0, 30.0, 30.0),
    ];
    done(swept_runs(
        "sweep",
        &sides,
        &points,
        &corners,
        false,
        Point3::Z,
        60.0,
    ))
}
