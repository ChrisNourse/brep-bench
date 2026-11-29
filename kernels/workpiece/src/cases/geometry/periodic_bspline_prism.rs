//! A prism standing on the xy plane, from z = 0 to z = 10, whose section is a closed, periodic
//! B-spline curve: a square with rounded corners, rounded all the way to the middle of each side.
use crate::prelude::*;
use workpiece_core::math::Point2;

pub fn build(_: &mut Scene) -> Built {
    // The periodic uniform quadratic B-spline on the polygon `corners`
    // as its parabolic arcs: each from the middle of a side, by the
    // corner, to the middle of the next side.
    let rounded = |corners: [Point2; 4]| -> [[Point2; 3]; 4] {
        std::array::from_fn(|k| {
            let (before, corner, after) = (corners[(k + 3) % 4], corners[k], corners[(k + 1) % 4]);
            [(before + corner) / 2.0, corner, (corner + after) / 2.0]
        })
    };
    let arcs = rounded([
        Point2::new(10.0, 10.0),
        Point2::new(-10.0, 10.0),
        Point2::new(-10.0, -10.0),
        Point2::new(10.0, -10.0),
    ]);
    let mut outline = hand::Sided::default();
    for arc in &arcs {
        outline.bezier(arc);
    }
    let points = outline.points;
    carried(
        &outline.sides,
        &|_| points.clone(),
        Point3::ZERO,
        Point3::new(0.0, 0.0, 10.0),
        Point3::Y,
        40.0,
    )
}
