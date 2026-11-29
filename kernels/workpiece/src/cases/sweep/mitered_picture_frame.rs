//! A picture frame: a molding swept around a rectangle, mitered at its four corners.
use crate::prelude::*;
use workpiece_core::math::Point2;
use workpiece_shape::swept::{polygon, swept_runs};

pub fn build(_: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    // (s, z) with s out from the path: the section's x is to
    // the left of the way around, which goes counter-clockwise.
    let outline: Vec<Point2> = [
        (0.0, 2.0),
        (3.0, 2.0),
        (3.0, 0.0),
        (8.0, 0.0),
        (8.0, 6.0),
        (0.0, 6.0),
    ]
    .into_iter()
    .map(|(s, z)| Point2::new(-s, z))
    .collect();
    let (sides, points) = polygon(&outline);
    let corners = [
        Point3::new(-30.0, -20.0, 0.0),
        Point3::new(30.0, -20.0, 0.0),
        Point3::new(30.0, 20.0, 0.0),
        Point3::new(-30.0, 20.0, 0.0),
    ];
    done(swept_runs(
        "sweep",
        &sides,
        &points,
        &corners,
        true,
        Point3::Z,
        100.0,
    ))
}
