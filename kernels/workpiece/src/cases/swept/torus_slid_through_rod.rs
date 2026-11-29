//! A rod, the cylinder of radius 5 about the z axis from z = 0 to z = 20, grooved along its length
//! by a wheel slid past it. The wheel is a torus: its axis is parallel to the y axis, the circle
//! through its tube's centers has radius 6, and its tube has radius 2. It starts with its center at
//! (11.5, 0, −9), so the part of its tube nearest the rod is centered 5.5 from the rod's axis and
//! reaches 1.5 into it, and the whole wheel is below the rod. It slides without turning along the z
//! axis, up to center (11.5, 0, 29), where the whole wheel is above the rod. Cut from the rod
//! everything the wheel passes through.
use crate::prelude::*;
use workpiece_core::math::Point2;
use workpiece_core::world::topo::Curve3;
use workpiece_shape::swept::{Outline, steady, swept};

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    let curve = |made: Result<Curve3, _>| made.map_err(|_| Grade::Crashed("setup: a path".into()));
    // What a torus about a line along y through (`x`, `y`), of these
    // radii, passes through as it slides along z: all within the
    // tube's radius of a line.
    let slid = |y: f64, major: f64, minor: f64| {
        let (x, w) = (11.5, std::f64::consts::FRAC_1_SQRT_2);
        let (lo, hi) = (x - major, x + major);
        let line = |a: (f64, f64), b: (f64, f64)| {
            (
                (1, vec![0.0, 0.0, 1.0, 1.0], 2),
                vec![(Point2::new(a.0, a.1), 1.0), (Point2::new(b.0, b.1), 1.0)],
            )
        };
        let arc = |c: f64, from: (f64, f64), to: (f64, f64)| {
            let p = |d: (f64, f64)| Point2::new(c + d.0 * minor, y + d.1 * minor);
            (
                (2, vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 3),
                vec![
                    (p(from), 1.0),
                    (p((from.0 + to.0, from.1 + to.1)), w),
                    (p(to), 1.0),
                ],
            )
        };
        let pieces = [
            line((lo, y - minor), (hi, y - minor)),
            arc(hi, (0.0, -1.0), (1.0, 0.0)),
            arc(hi, (1.0, 0.0), (0.0, 1.0)),
            line((hi, y + minor), (lo, y + minor)),
            arc(lo, (0.0, 1.0), (-1.0, 0.0)),
            arc(lo, (-1.0, 0.0), (0.0, -1.0)),
        ];
        let sides = pieces.iter().map(|p| p.0.clone()).collect();
        let points: Vec<(Point2, f64)> = pieces.iter().flat_map(|p| p.1.clone()).collect();
        let at = steady(&points);
        let path = curve(Curve3::line(
            Point3::new(0.0, 0.0, -5.0),
            Point3::new(0.0, 0.0, 25.0),
        ))?;
        done(swept(
            &format!("slid{minor}"),
            &Outline { sides, at: &at },
            &path,
            (0.0, 1.0),
            Point3::Y,
            60.0,
        ))
    };
    let rod = rod(s, 2, [0.0, 0.0], 0.0, 20.0, 5.0, 0.0)?;
    apply(Op::Cut, &rod, &slid(0.0, 6.0, 2.0)?)
}
