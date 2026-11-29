//! A square of side 2 swept along 350° of an arc. The arc lies in the xy plane about the z axis,
//! with radius 10, and runs anticlockwise seen from +z from (10, 0, 0), through (0, 10, 0), (−10,
//! 0, 0) and (0, −10, 0), to (10 cos 350°, 10 sin 350°, 0). The square starts in the xz plane,
//! centered on the arc's start, from (9, 0, −1) to (11, 0, 1), its sides parallel to the x and z
//! axes. It stays square to the path, and the ends are flat. They face each other across a gap of
//! 10° between the planes through the z axis at 350° and at 0°.
use crate::prelude::*;
use workpiece_core::math::Point2;
use workpiece_shape::arcs::ellipse;
use workpiece_shape::swept::{Outline, polygon, steady, swept};

pub fn build(_: &mut Scene) -> Built {
    // The arc of radius 10 about z, from +x round 350°, the square
    // about it with its sides along the arc's plane and square to it.
    let path = ellipse(
        Point3::ZERO,
        Point3::X * 10.0,
        Point3::Y * 10.0,
        350.0_f64.to_radians(),
    );
    let (sides, points) = polygon(&[
        Point2::new(-1.0, -1.0),
        Point2::new(1.0, -1.0),
        Point2::new(1.0, 1.0),
        Point2::new(-1.0, 1.0),
    ]);
    let at = steady(&points);
    done(swept(
        "sweep",
        &Outline { sides, at: &at },
        &path,
        path.domain(),
        Point3::Z,
        30.0,
    ))
}
