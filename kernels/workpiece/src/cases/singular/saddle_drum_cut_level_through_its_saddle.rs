//! The drum of `geometry/saddle-drum`, its floor flat at z = 0, its side the cylinder of radius 8
//! about the z axis and its top the saddle z = 10 + xy/8, made as that case says, as the bilinear
//! B-spline patch on the corners of the square −10 ≤ x, y ≤ 10. Cut away everything above the plane
//! z = 10, and keep what lies on and below it: every point with x² + y² ≤ 64 and 0 ≤ z ≤ min(10, 10
//! + xy/8). If you cut with a block, make it reach past the drum on every side but its floor.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    // What of `solid` is behind the plane through `at` across `normal`.
    let behind = |solid: &Solid, at: [f64; 3], normal: [f64; 3]| -> Built {
        let halves =
            workpiece_shape::halves(solid, Point3::from_array(at), Point3::from_array(normal));
        halves
            .map(|[_, behind]| behind)
            .map_err(|why| Grade::Refused(format!("{why:#}")))
    };
    use workpiece_core::math::Point2;
    use workpiece_core::world::topo::Curve3;
    use workpiece_shape::swept::{Outline, polygon, swept};
    // All over the saddle z = 10 + xy/8 above the square: a
    // section across x whose floor leans as x goes.
    let (sides, _) = polygon(&[Point2::ZERO, Point2::X, Point2::ONE, Point2::Y]);
    let at = |f: f64| {
        let x = -10.0 + 20.0 * f;
        polygon(&[
            Point2::new(-10.0, 10.0 - 1.25 * x),
            Point2::new(10.0, 10.0 + 1.25 * x),
            Point2::new(10.0, 40.0),
            Point2::new(-10.0, 40.0),
        ])
        .1
    };
    let path = Curve3::line(Point3::new(-10.0, 0.0, 0.0), Point3::new(10.0, 0.0, 0.0))
        .map_err(|_| Grade::Crashed("setup: a path".into()))?;
    let above = swept(
        "above",
        &Outline { sides, at: &at },
        &path,
        (0.0, 1.0),
        Point3::Z,
        60.0,
    )
    .map_err(|why| Grade::Refused(format!("{why:#}")))?;
    let whole = rod(s, 2, [0.0, 0.0], 0.0, 30.0, 8.0, 0.3)?;
    let drum = apply(Op::Cut, &whole, &above)?;
    behind(&drum, [0.0, 0.0, 10.0], [0.0, 0.0, 1.0])
}
