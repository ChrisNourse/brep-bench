//! A face gear's 30 teeth cut whole by a cylindrical worm turning in mesh with it, as a hob cuts: a
//! helicon pair, the worm over the gear's face on a shaft square to the gear's and 30 from it.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    Err(Grade::Refused(
        "no sweep of a solid: the face gear's teeth is what the worm's thread sweeps under the generating motion (the worm's turn and the gear's at the pair's ratio), bounded by envelopes of the tool's faces that the kernel cannot make; its other operations give no such solid"
            .into(),
    ))
}
