//! A circle of radius 2 swept along a quarter turn of an arc. The arc lies in the xy plane about
//! the z axis, with radius 10, and runs from (10, 0, 0) to (0, 10, 0). The section stays square to
//! the path, and the ends are flat.
use crate::prelude::*;
use workpiece_core::math::Point2;
use workpiece_core::world::topo::Curve3;
use workpiece_shape::swept::{Outline, circle, steady, swept};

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
    let (sides, points) = circle(Point2::ZERO, 2.0);
    let at = steady(&points);
    let path = quarter(10.0)?;
    done(swept(
        "sweep",
        &Outline { sides, at: &at },
        &path,
        (0.0, 1.0),
        Point3::Z,
        20.0,
    ))
}
