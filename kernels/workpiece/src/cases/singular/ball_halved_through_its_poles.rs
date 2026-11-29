//! A ball of radius 5 centered on the origin, with everything on the side x < 0 of the yz plane cut
//! away. What is left is the half ball on the side of +x: half the sphere and the disk of radius 5
//! in the yz plane.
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
    behind(&ball, [0.0; 3], [-1.0, 0.0, 0.0])
}
