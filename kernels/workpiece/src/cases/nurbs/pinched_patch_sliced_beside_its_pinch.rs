//! A block under a curved top, sliced by a plane. The top is trimmed on a Bézier patch that pinches
//! to a point just outside the face: its parametrization is singular there alone, and the plane
//! passes 0.002 from it.
use crate::misc::*;
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    let x = [-1.0, 1.0, -1.0, 1.0];
    let t = [-1.0, -1.0 / 3.0, 1.0 / 3.0, 1.0];
    let patch = bezier_patch((3, 3), &|i, j| Point3::new(x[i], x[j], 0.5 + t[i] * t[j]))?;
    // The block under the face: the patch cut down to its part.
    let a = block_under(&sub_patch(&patch, (0.55, 1.0), (0.55, 1.0))?)?;
    // Where −x + y + z/10 ≤ 13/250.
    behind(&a, Point3::new(0.0, 0.0, 0.52), Point3::new(-1.0, 1.0, 0.1))
}
