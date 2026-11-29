//! A ball of radius 1 centered at (5, 0, 0), at the end of an arm of length 5 from the z axis.
//! Sweep it by a rigid motion that turns it about the z axis while sliding it along x, both at a
//! steady rate: at each instant t from 0 to 1 the ball is turned right-handed about the z axis by
//! 180°·t and then slid by (25t, 0, 0). The solid is everything the ball passes through.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_core::math::Point2;
use workpiece_core::world::topo::Curve3;
use workpiece_shape::swept::{Outline, circle, steady, swept};

pub fn build(s: &mut Scene) -> Built {
    // No sweep of a solid. A ball's sweep is the tube about its center's
    // path with a ball at each end; the path, the trochoid
    // c(t) = (5 cos πt + 25t, 5 sin πt, 0), turns no tighter than 1.75,
    // wider than the ball, so the tube does not fold. The path as cubics
    // a 64th of the motion each, with the trochoid's own points and
    // directions at their ends (as `ball-thread-groove` makes its helix).
    let pi = std::f64::consts::PI;
    let at = |t: f64| Point3::new(5.0 * (pi * t).cos() + 25.0 * t, 5.0 * (pi * t).sin(), 0.0);
    let way = |t: f64| {
        Point3::new(
            -5.0 * pi * (pi * t).sin() + 25.0,
            5.0 * pi * (pi * t).cos(),
            0.0,
        )
    };
    let pieces = 64_usize;
    let step = 1.0 / pieces as f64;
    let mut points = vec![at(0.0)];
    let mut knots = vec![0.0; 4];
    for k in 0..pieces {
        let (a, b) = (step * k as f64, step * (k + 1) as f64);
        points.extend([
            at(a) + way(a) * (step / 3.0),
            at(b) - way(b) * (step / 3.0),
            at(b),
        ]);
        knots.extend([(k + 1) as f64; 3]);
    }
    knots.push(pieces as f64);
    let path = given(Curve3::new(3, knots, points, None))?;
    let (sides, points) = circle(Point2::ZERO, 1.0);
    let at_ = steady(&points);
    let mut all = kernel(swept(
        "tube",
        &Outline { sides, at: &at_ },
        &path,
        path.domain(),
        Point3::Z,
        30.0,
    ))?;
    let skew = rotation(Point3::new(1.0, 2.0, 3.0).normalize(), 1.0);
    for t in [0.0, 1.0] {
        all = apply(Op::Union, &all, &ball(s, at(t).to_array(), 1.0, skew)?)?;
    }
    Ok(all)
}
