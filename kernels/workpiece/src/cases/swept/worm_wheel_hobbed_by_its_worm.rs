//! A worm wheel's 30 teeth cut whole by its worm turning in mesh with it, as a hob cuts: a single-
//! start worm of module 2 and pitch radius 10, the shafts square and 40 apart.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    Err(Grade::Refused(
        "no sweep of a solid: the wheel's teeth is what the worm's thread sweeps under the generating motion (the worm's turn and the wheel's at the pair's ratio), bounded by envelopes of the tool's faces that the kernel cannot make; its other operations give no such solid"
            .into(),
    ))
}
