//! A solid lofted through rectangles, its shape set by four guide curves: a slab that is pinched
//! almost to nothing on its way up, while its long sides turn from x to y.
use crate::prelude::*;
use workpiece_core::math::Point2;
use workpiece_core::world::topo::Curve3;
use workpiece_shape::swept::{Outline, polygon, swept};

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
            60.0,
        )
        .map_err(|why| Grade::Refused(format!("{why:#}")))
    };
    let lines = |n: usize| vec![(1, vec![0.0, 0.0, 1.0, 1.0], 2); n];
    // A rectangle of half sides `a` and `b`, turned by `angle`.
    let turned = |a: f64, b: f64, angle: f64| {
        let turn = |p: Point2| from_angle(angle).rotate(p);
        polygon(&[
            turn(Point2::new(-a, -b)),
            turn(Point2::new(a, -b)),
            turn(Point2::new(a, b)),
            turn(Point2::new(-a, b)),
        ])
        .1
    };
    // Where the guide with these control heights is at the height z,
    // and what the coordinate with these control values is there.
    let bezier = |c: [f64; 4], t: f64| {
        let u = 1.0 - t;
        u * u * u * c[0] + 3.0 * u * u * t * c[1] + 3.0 * u * t * t * c[2] + t * t * t * c[3]
    };
    let heights = [0.0, 8.0, 19.0, 24.0];
    let on_guide = |z: f64| {
        let (mut lo, mut hi) = (0.0_f64, 1.0_f64);
        for _ in 0..80 {
            let mid = (lo + hi) / 2.0;
            if bezier(heights, mid) < z {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        (lo + hi) / 2.0
    };
    up(24.0, lines(4), &|f| {
        let t = on_guide(24.0 * f);
        turned(
            bezier([12.0, 18.0, 15.0, 3.0], t),
            bezier([3.2, -2.8, 0.2, 12.2], t),
            0.0,
        )
    })
}
