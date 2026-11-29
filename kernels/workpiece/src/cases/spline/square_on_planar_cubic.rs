//! A bar of square section, 20 × 20, bent along a planar cubic Bézier curve in the xy plane. The
//! curve's four control points are (0, 0, 0), (16, 12, 0), (18, 26, 0) and (12, 34, 0): it leaves
//! the origin along (4, 3, 0) and bends steadily to the left, a quarter turn in all, to arrive at
//! (12, 34, 0) heading along (−3, 4, 0). It bends tightest at its end, where its radius of
//! curvature is 15.
use crate::prelude::*;
use workpiece_core::math::Point2;
use workpiece_core::world::topo::Curve3;
use workpiece_shape::swept::{Outline, Sides, Weighted, polygon, steady, swept};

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
        polygon(&[
            Point2::new(-10.0, -10.0),
            Point2::new(10.0, -10.0),
            Point2::new(10.0, 10.0),
            Point2::new(-10.0, 10.0),
        ]),
        [
            [0.0, 0.0, 0.0],
            [16.0, 12.0, 0.0],
            [18.0, 26.0, 0.0],
            [12.0, 34.0, 0.0],
        ],
        100.0,
    )
}
