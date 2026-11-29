//! A ball of radius 5 centered on the origin, cut by the plane x + z = 5, which leans at 45° and
//! passes through (0, 0, 5) and (5, 0, 0). Cut away the cap on the side away from the center, where
//! x + z > 5, and keep the rest. The plane is 5/√2 from the center, so the cap is 5(1 − 1/√2) high,
//! and the cut face is a disk of radius 5/√2 centered on (2.5, 0, 2.5).
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    // What of `solid` is behind the plane through `at` across `normal`.
    let behind = |solid: &Solid, at: [f64; 3], normal: [f64; 3]| -> Built {
        let halves =
            workpiece_shape::halves(solid, Point3::from_array(at), Point3::from_array(normal));
        halves
            .map(|[_, behind]| behind)
            .map_err(|why| Grade::Refused(format!("{why:#}")))
    };
    let ball = ball(s, [0.0; 3], 5.0, ID)?;
    behind(&ball, [5.0, 0.0, 0.0], [1.0, 0.0, 1.0])
}
