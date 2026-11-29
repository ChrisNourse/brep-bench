//! A block, the box from (−6, −6, −8) to (36, 26, 0), with a groove cut into its top by a ring
//! carried along a spline, standing up like a wheel across it.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    Err(Grade::Refused(
        "no sweep of a solid: the ring is carried by a frame that turns as the curve turns (no screw), so which of its faces and edges touch what it sweeps changes along the way; its sweep is an envelope the kernel cannot make, and its other operations give no such solid"
            .into(),
    ))
}
