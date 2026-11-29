//! A pipe of circular section, radius 1, following a helix about the z axis, as in `sweep/helical-
//! pipe`, but forty turns long: a coil spring. The helix has radius 10 and rises 5 per turn. It
//! starts at (10, 0, 0), turns right-handed (from +x toward +y) and makes forty whole turns, ending
//! at (10, 0, 200). The section stays square to the path, and the pipe's ends are flat.
use crate::prelude::*;
use workpiece_core::math::Point2;
use workpiece_shape::swept::{Outline, circle, helix, steady, swept};

pub fn build(_: &mut Scene) -> Built {
    // The kernel's helix: radius 10 about z from (10, 0, 0), rising 5
    // a turn, right-handed, forty turns.
    let path = done(helix(
        Point3::ZERO,
        Point3::Z,
        Point3::new(10.0, 0.0, 0.0),
        5.0,
        40.0,
        0.0,
        false,
    ))?;
    let (sides, points) = circle(Point2::ZERO, 1.0);
    let at = steady(&points);
    done(swept(
        "sweep",
        &Outline { sides, at: &at },
        &path,
        path.domain(),
        Point3::Z,
        200.0,
    ))
}
