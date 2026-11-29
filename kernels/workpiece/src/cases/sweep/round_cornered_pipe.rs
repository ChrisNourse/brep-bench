//! A pipe of circular section swept along a path with one sharp corner, the section carried around
//! the corner by turning it about the corner.
use crate::prelude::*;
use workpiece_core::math::Point2;
use workpiece_core::world::topo::Curve3;
use workpiece_shape::swept::{Outline, circle, steady, swept};

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    let (sides, points) = circle(Point2::ZERO, 3.0);
    let run = |from: Point3, to: Point3, id: &str| {
        let line =
            Curve3::line(from, to).map_err(|e| Grade::Crashed(format!("setup: {e}")))?;
        let at = steady(&points);
        let outline = Outline {
            sides: sides.clone(),
            at: &at,
        };
        done(swept(id, &outline, &line, (0.0, 1.0), Point3::Z, 60.0))
    };
    let first = run(Point3::new(-30.0, 0.0, 0.0), Point3::ZERO, "first")?;
    let second = run(Point3::ZERO, Point3::new(0.0, 30.0, 0.0), "second")?;
    let skew = rotation(Point3::new(1.0, 2.0, 3.0).normalize(), 1.0);
    let corner = ball(s, [0.0; 3], 3.0, skew)?;
    let one = apply(Op::Union, &first, &corner)?;
    apply(Op::Union, &one, &second)
}
