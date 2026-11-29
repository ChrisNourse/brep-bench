//! A pipe of circular section, radius 8, swept along a cubic Bézier curve that does not lie in a
//! plane. The curve's four control points are (0, 0, 0), (12, 16, 0), (26, 8, 0) and (24, 0, 16):
//! it leaves the origin along (3, 4, 0), swings around to the right and rises out of the xy plane
//! to end at (24, 0, 16), arriving along (−1, −4, 8). Its torsion never vanishes, and its radius of
//! curvature is least, 10.28, a little past the middle of the curve.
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
        circle(Point2::ZERO, 8.0),
        [
            [0.0, 0.0, 0.0],
            [12.0, 16.0, 0.0],
            [26.0, 8.0, 0.0],
            [24.0, 0.0, 16.0],
        ],
        80.0,
    )
}
