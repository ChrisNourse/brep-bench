//! A prism 10 tall standing on the xy plane, from z = 0 to z = 10, whose section is a peanut: the
//! region inside a closed, uniform, periodic cubic B-spline curve in the plane z = 0.
use crate::prelude::*;
use workpiece_core::math::Point2;

pub fn build(_: &mut Scene) -> Built {
    let hull = [
        (14.0, 0.0),
        (12.0, 8.0),
        (4.0, 6.0),
        (0.0, -21.0 / 8.0),
        (-4.0, 6.0),
        (-12.0, 8.0),
        (-14.0, 0.0),
        (-12.0, -8.0),
        (-4.0, -6.0),
        (0.0, 21.0 / 8.0),
        (4.0, -6.0),
        (12.0, -8.0),
    ]
    .map(|(x, y)| Point2::new(x, y));
    // Each span of the periodic uniform cubic as a Bézier piece.
    let mut outline = hand::Sided::default();
    for k in 0..hull.len() {
        let p: [Point2; 4] = std::array::from_fn(|i| hull[(k + i) % hull.len()]);
        outline.bezier(&[
            (p[0] + p[1] * 4.0 + p[2]) / 6.0,
            (p[1] * 2.0 + p[2]) / 3.0,
            (p[1] + p[2] * 2.0) / 3.0,
            (p[1] + p[2] * 4.0 + p[3]) / 6.0,
        ]);
    }
    let points = outline.points;
    carried(
        &outline.sides,
        &|_| points.clone(),
        Point3::ZERO,
        Point3::new(0.0, 0.0, 10.0),
        Point3::Y,
        60.0,
    )
}
