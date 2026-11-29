//! The block under the bicubic Bézier dome of `nurbs/bezier-dome`, with everything above the
//! inclined plane z = 4 + x/2 cut away.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    // What is behind the plane z = 4 + x/2, seen from above it.
    let halves = workpiece_shape::halves(
        &bezier_dome()?,
        Point3::new(0.0, 0.0, 4.0),
        Point3::new(-0.5, 0.0, 1.0),
    );
    halves
        .map(|[_, behind]| behind)
        .map_err(|why| Grade::Refused(format!("{why:#}")))
}
