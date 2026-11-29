//! A pipe of circular section, radius 1, following a helix about the z axis. The helix has radius
//! 10 and rises 5 per turn. It starts at (10, 0, 0), turns right-handed (from +x toward +y) and
//! makes three whole turns. The section stays square to the path. Each end is closed by a half ball
//! of radius 1, as a ball rolled along the helix would leave.
use crate::prelude::*;
use workpiece_core::math::Point2;
use workpiece_core::world::topo::Curve3;
use workpiece_shape::swept::{Outline, circle, steady, swept};

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    // The helix as cubics an eighth of a turn each, with the
    // helix's own directions at their ends.
    let (radius, rise, turns, pieces) = (10.0_f64, 5.0_f64, 3.0_f64, 24_usize * 4);
    let step = turns * std::f64::consts::TAU / pieces as f64;
    let at = |a: f64| {
        Point3::new(
            radius * libm::cos(a),
            radius * libm::sin(a),
            rise * a / std::f64::consts::TAU,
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
    let path = Curve3::new(3, knots, points, None)
        .map_err(|e| Grade::Crashed(format!("setup: {e}")))?;
    let (sides, points) = circle(Point2::ZERO, 1.0);
    let at = steady(&points);
    let range = path.domain();
    let pipe = done(swept(
        "sweep",
        &Outline { sides, at: &at },
        &path,
        range,
        Point3::Z,
        30.0,
    ))?;
    // A ball at each end, turned to no plane of the pipe's.
    let skew = rotation(Point3::new(1.0, 2.0, 3.0).normalize(), 1.0);
    let (first, last) = (path.point_at(range.0), path.point_at(range.1));
    let one = apply(Op::Union, &pipe, &ball(s, first.to_array(), 1.0, skew)?)?;
    apply(Op::Union, &one, &ball(s, last.to_array(), 1.0, skew)?)
}
