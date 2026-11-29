//! The transition piece of `loft/square-to-round`, three times larger: from a square at its foot to
//! a circle at its top, a loft from four straight sides to one round one.
use crate::prelude::*;
use workpiece_core::math::Point2;
use workpiece_core::world::topo::Curve3;
use workpiece_shape::swept::{Outline, swept};

pub fn build(_: &mut Scene) -> Built {
    let up = |height: f64,
              sides: Vec<(usize, Vec<f64>, usize)>,
              at: &dyn Fn(f64) -> Vec<(Point2, f64)>| {
        let path = Curve3::line(Point3::ZERO, Point3::new(0.0, 0.0, height))
            .map_err(|e| Grade::Crashed(format!("setup: {e}")))?;
        swept(
            "loft",
            &Outline { sides, at },
            &path,
            (0.0, 1.0),
            Point3::Y,
            180.0,
        )
        .map_err(|why| Grade::Refused(format!("{why:#}")))
    };
    // A side of the square to a point of the circle, then a
    // corner to a quarter of the circle.
    let foot = [(-60.0, -60.0), (60.0, -60.0), (60.0, 60.0), (-60.0, 60.0)];
    let round = [(0.0, -45.0), (45.0, 0.0), (0.0, 45.0), (-45.0, 0.0)];
    let w = std::f64::consts::FRAC_1_SQRT_2;
    let mut sides = Vec::new();
    for _ in 0..4 {
        sides.push((1, vec![0.0, 0.0, 1.0, 1.0], 2));
        sides.push((2, vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 3));
    }
    up(90.0, sides, &|f| {
        let p = |a: (f64, f64)| Point2::new(a.0, a.1);
        let mut all = Vec::new();
        for k in 0..4 {
            let (a, b) = (p(foot[k]), p(foot[(k + 1) % 4]));
            let (r, q) = (p(round[k]), p(round[(k + 1) % 4]));
            all.push((a.lerp(r, f), 1.0));
            all.push((b.lerp(r, f), 1.0));
            all.push((b.lerp(r, f), 1.0));
            all.push((b.lerp(r + q, f), w));
            all.push((b.lerp(q, f), 1.0));
        }
        all
    })
}
