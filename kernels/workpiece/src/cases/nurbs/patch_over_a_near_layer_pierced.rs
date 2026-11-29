//! A block under a curved top, with a square hole cut straight through it. The top is trimmed on a
//! Bézier patch that runs on past the face and folds back to a second layer lying just beneath the
//! face, a few ten-thousandths below it.
use crate::misc::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let x = [1.0, 0.0, -1.0 / 3.0, 0.0, 1.0];
    let z = [0.799, 0.2005, 0.8, 0.1995, 0.801];
    let patch = bezier_patch((4, 1), &|i, j| {
        Point3::new(x[i], j as f64, z[i] + j as f64 / 10.0)
    })?;
    // The block under the face: the patch cut down to its part.
    let a = block_under(&sub_patch(&patch, (0.65, 1.0), (0.0, 1.0))?)?;
    let hole = block(s, [0.4, 0.3, -1.0], [0.7, 0.6, 3.0])?;
    apply(Op::Cut, &a, &hole)
}
