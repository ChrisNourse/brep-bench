//! A wheel cut by a plus-shaped tool that turns in mesh with it, as a gear shaper cuts.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    Err(Grade::Refused(
        "no sweep of a solid: the wheel's cut is what the plus-shaped prism sweeps under the generating motion (its turn and the wheel's about parallel axes, a planar motion whose paths are epitrochoids), bounded by envelopes of the tool's faces that the kernel cannot make; its other operations give no such solid"
            .into(),
    ))
}
