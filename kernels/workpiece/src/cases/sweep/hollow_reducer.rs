//! A hollow square tube that tapers along the y axis, from y = 0 to y = 40.
use crate::prelude::*;
use workpiece_core::math::Point2;
use workpiece_core::world::topo::Curve3;
use workpiece_shape::swept::{Outline, polygon, swept};

pub fn build(_: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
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
    let path = Curve3::line(Point3::ZERO, Point3::new(0.0, 40.0, 0.0))
        .map_err(|e| Grade::Crashed(format!("setup: {e}")))?;
    duct(&path, &|f| 12.0 - 6.0 * f, 2.0, 60.0)
}
