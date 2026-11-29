//! A rod, the cylinder of radius 5 about the z axis from z = 0 to z = 20, threaded by a bar whose
//! section is a closed B-spline curve, carried along a screw.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_core::math::Point2;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let rod = rod(s, 2, [0.0, 0.0], 0.0, 20.0, 5.0, 0.0)?;
    let bar = bar(s)?;
    // Right-handed about the z axis, rising 6 a turn, from a turn of −90° to one of 1350°.
    let screw = Motion::Screw {
        origin: Point3::ZERO,
        axis: Point3::Z,
        from: (-90f64).to_radians(),
        to: 1350f64.to_radians(),
        rise: 6.0 / std::f64::consts::TAU,
    };
    let groove = kernel(passed(&bar, &screw, "groove"))?;
    apply(Op::Cut, &rod, &groove)
}

/// The bar: within the closed uniform cubic B-spline on its seven control points (x, z) in the
/// plane y = 0, carried from y = −8 to y = 8.
pub fn bar(_: &mut Scene) -> Built {
    let control = [
        (3.5, 0.0),
        (4.5, -1.5),
        (8.0, -1.5),
        (12.0, -1.0),
        (12.0, 1.0),
        (8.0, 1.5),
        (4.5, 1.5),
    ];
    // Carried along +y with z up, the section's x is along −x.
    let p: Vec<Point2> = control.iter().map(|&(x, z)| Point2::new(-x, z)).collect();
    // Each span of the periodic spline as the cubic Bézier it is.
    let n = p.len();
    let mut outline = hand::Sided::default();
    for k in 0..n {
        let [a, b, c, d] = [p[k], p[(k + 1) % n], p[(k + 2) % n], p[(k + 3) % n]];
        outline.bezier(&[
            (a + b * 4.0 + c) / 6.0,
            (b * 2.0 + c) / 3.0,
            (b + c * 2.0) / 3.0,
            (b + c * 4.0 + d) / 6.0,
        ]);
    }
    let points = outline.points;
    carried(
        &outline.sides,
        &|_| points.clone(),
        Point3::new(0.0, -8.0, 0.0),
        Point3::new(0.0, 8.0, 0.0),
        Point3::Z,
        30.0,
    )
}
