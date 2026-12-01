//! The block from the floor up to a quartic Bézier patch that folds back over itself past the top
//! face, its top the patch trimmed to 13/20 ≤ u ≤ 1; less the box [1/20, 1/2] × [−1, 1/2] × [−1, 3]
//! across the top's rim, where the folded-back part covers the face again.
use springrep::boolean::difference;
use springrep::topo::Brep;

use crate::shared::e;
use crate::shared::nurbs::{ribbon, trimmed_prism};
use crate::shared::tangent::between;

pub fn build() -> Result<Brep, String> {
    let patch = ribbon(&[1., 0., -1. / 3., 0., 1.], &[0.8, 0.2, 0.8, 0.2, 0.8])?;
    let block = trimmed_prism(patch, (0.65, 1.), (0., 1.), 0., "block")
        .map_err(|err| format!("sewing the block under the patch: {err}"))?;
    let notch = between([0.05, -1., -1.], [0.5, 0.5, 3.], "notch")?;
    difference(&block, &notch).map_err(|err| format!("the notch: {}", e(err)))
}
