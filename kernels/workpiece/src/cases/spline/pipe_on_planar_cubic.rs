//! A pipe of circular section, radius 20, swept along a planar cubic Bézier curve in the xy plane.
//! The curve's four control points are (0, 0, 0), (12, −16, 0), (32, −16, 0) and (44, 0, 0): it
//! leaves the origin heading down and to the right, along (3, −4, 0), dips to y = −12 at x = 22 and
//! climbs back to (44, 0, 0), arriving along (3, 4, 0). The curve is a polynomial cubic, not a
//! circular arc: its radius of curvature runs from 24 at its lowest point to 37.5 at its ends.
use crate::prelude::*;
use workpiece_core::math::Point2;
use workpiece_core::world::topo::Curve3;
use workpiece_shape::swept::{Outline, Sides, Weighted, circle, steady, swept};

pub fn build(_: &mut Scene) -> Built {
    // The outline carried along the cubic Bézier curve of this hull,
    // square to it, with z up.
    let followed = |outline: (Sides, Weighted), hull: [[f64; 3]; 4], size: f64| {
        let path = Curve3::new(
            3,
            bezier_knots(3),
            hull.map(Point3::from_array).to_vec(),
            None,
        )
        .map_err(|e| Grade::Crashed(format!("setup: {e}")))?;
        let (sides, points) = outline;
        let at = steady(&points);
        swept(
            "followed",
            &Outline { sides, at: &at },
            &path,
            path.domain(),
            Point3::Z,
            size,
        )
        .map_err(|why| Grade::Refused(format!("{why:#}")))
    };
    followed(
        circle(Point2::ZERO, 20.0),
        [
            [0.0, 0.0, 0.0],
            [12.0, -16.0, 0.0],
            [32.0, -16.0, 0.0],
            [44.0, 0.0, 0.0],
        ],
        120.0,
    )
}
