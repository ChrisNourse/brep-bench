//! A rod, the cylinder of radius 5 about the z axis from z = 0 to z = 20, with a round-bottomed
//! helical groove cut around it by a ball of radius 1. The ball's center follows a helix of radius
//! 5 about the z axis, so it runs on the rod's surface: it starts at (5, 0, −2), turns right-handed
//! (from +x toward +y) and rises 4 each turn, for six whole turns, ending at (5, 0, 22). The ball
//! is clear of the rod at both ends. Cut from the rod everything the ball passes through.
use crate::prelude::*;
use workpiece_core::math::Point2;
use workpiece_core::world::topo::Curve3;
use workpiece_shape::swept::{Outline, circle, steady, swept};

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    let curve = |made: Result<Curve3, _>| made.map_err(|_| Grade::Crashed("setup: a path".into()));
    // The tube a ball of `radius` leaves along `path`.
    let tube = |path: &Curve3, radius: f64, size: f64| {
        let (sides, points) = circle(Point2::ZERO, radius);
        let at = steady(&points);
        done(swept(
            "tube",
            &Outline { sides, at: &at },
            path,
            path.domain(),
            Point3::Z,
            size,
        ))
    };
    let (radius, rise, turns, pieces) = (5.0_f64, 4.0_f64, 6.0_f64, 48_usize * 4);
    let step = turns * std::f64::consts::TAU / pieces as f64;
    let at = |a: f64| {
        Point3::new(
            radius * libm::cos(a),
            radius * libm::sin(a),
            rise * a / std::f64::consts::TAU - 2.0,
        )
    };
    let way = |a: f64| {
        Point3::new(
            -radius * libm::sin(a),
            radius * libm::cos(a),
            rise / std::f64::consts::TAU,
        )
    };
    let handle = 4.0 / 3.0 * libm::tan(step / 4.0);
    let mut points = vec![at(0.0)];
    let mut knots = vec![0.0; 4];
    for k in 0..pieces {
        let (a, b) = (step * k as f64, step * (k + 1) as f64);
        points.extend([at(a) + way(a) * handle, at(b) - way(b) * handle, at(b)]);
        knots.extend([(k + 1) as f64; 3]);
    }
    knots.push(pieces as f64);
    let path = curve(Curve3::new(3, knots, points, None))?;
    let rod = rod(s, 2, [0.0, 0.0], 0.0, 20.0, 5.0, 0.0)?;
    apply(Op::Cut, &rod, &tube(&path, 1.0, 40.0)?)
}
