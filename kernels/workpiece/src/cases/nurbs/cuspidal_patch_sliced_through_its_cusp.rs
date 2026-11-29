//! A block under a curved top, sliced by a plane. The top is trimmed on a Bézier patch that runs on
//! past the face to a cusp, a hundredth beyond the face's edge, and back out on its other side; the
//! plane passes through the cusp.
use crate::misc::*;
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    let (x, z) = ([1.0, -1.0 / 3.0, -1.0 / 3.0, 1.0], [-0.5, 1.5, -0.5, 1.5]);
    let patch = bezier_patch((3, 1), &|i, j| {
        Point3::new(x[i], j as f64, z[i] + j as f64 / 10.0)
    })?;
    // The block under the face: the patch cut down to its part.
    let a = block_under(&sub_patch(&patch, (0.55, 1.0), (0.0, 1.0))?)?;
    // On or below z = 11y/10.
    behind(&a, Point3::ZERO, Point3::new(0.0, -1.1, 1.0))
}
