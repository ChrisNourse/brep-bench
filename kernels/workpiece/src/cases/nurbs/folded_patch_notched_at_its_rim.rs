//! A block under a curved top, with a corner notched out of it by a box. The top is the interesting
//! face: it is trimmed on a Bézier patch that runs on past the face, folds back over itself, and
//! covers the face a second time.
use crate::misc::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let x = [1.0, 0.0, -1.0 / 3.0, 0.0, 1.0];
    let z = [0.8, 0.2, 0.8, 0.2, 0.8];
    let patch = bezier_patch((4, 1), &|i, j| {
        Point3::new(x[i], j as f64, z[i] + j as f64 / 10.0)
    })?;
    // The block under the face: the patch cut down to its part.
    let a = block_under(&sub_patch(&patch, (0.65, 1.0), (0.0, 1.0))?)?;
    let notch = block(s, [0.05, -1.0, -1.0], [0.5, 0.5, 3.0])?;
    apply(Op::Cut, &a, &notch)
}
