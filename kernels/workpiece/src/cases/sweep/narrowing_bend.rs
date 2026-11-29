//! A hollow square duct that narrows as it bends through a quarter turn. Its centerline is an arc
//! of radius 30 in the xy plane about the z axis, from (30, 0, 0) to (0, 30, 0).
use crate::prelude::*;
use workpiece_core::math::Point2;
use workpiece_core::world::topo::Curve3;
use workpiece_shape::swept::{Outline, polygon, swept};

pub fn build(_: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    // A quarter of a circle of `radius` in the xy plane about z, from +x.
    let quarter = |radius: f64| {
        Curve3::new(
            2,
            vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            vec![
                Point3::new(radius, 0.0, 0.0),
                Point3::new(radius, radius, 0.0),
                Point3::new(0.0, radius, 0.0),
            ],
            Some(vec![1.0, std::f64::consts::FRAC_1_SQRT_2, 1.0]),
        )
        .map_err(|e| Grade::Crashed(format!("setup: {e}")))
    };
    let square = |h: f64| {
        [
            Point2::new(-h, -h),
            Point2::new(h, -h),
            Point2::new(h, h),
            Point2::new(-h, h),
        ]
    };
    // A square duct: its outside less its inside, each half as wide as
    // `half` says at each share of the way.
    let duct = |path: &Curve3, half: &dyn Fn(f64) -> f64, wall: f64, size: f64| -> Built {
        let tube = |less: f64, id: &str| {
            let (sides, _) = polygon(&square(1.0));
            let at = |f: f64| polygon(&square(half(f) - less)).1;
            let outline = Outline { sides, at: &at };
            done(swept(id, &outline, path, path.domain(), Point3::Z, size))
        };
        apply(Op::Cut, &tube(0.0, "outside")?, &tube(wall, "inside")?)
    };
    duct(&quarter(30.0)?, &|f| 9.0 - 3.0 * f, 2.0, 60.0)
}
