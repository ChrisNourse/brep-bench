//! A rod, the cylinder of radius 5 about the z axis from z = 0 to z = 20, threaded by a pointed
//! cone that points at the rod's axis, carried along a screw, as an engraving bit chases a thread.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    Err(Grade::Refused(
        "no sweep of a solid: the cone is carried along a screw, and its conical side touches what it sweeps along a curve that is none of its own lines or circles; what it sweeps is bounded by the screw's sweep of that contact curve, an envelope the implementation would have to compute (the kernel sweeps sections along a helix, and no fixed section of the cone sweeps the same solid)"
            .into(),
    ))
}
