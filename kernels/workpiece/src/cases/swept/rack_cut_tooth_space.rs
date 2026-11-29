//! A gear blank with one tooth space cut by a rack tooth rolled around it, as a gear is generated:
//! module 2, 20 teeth, 20° pressure angle.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    Err(Grade::Refused(
        "no sweep of a solid: the tooth space is what the rack tooth sweeps under the generating motion (the rack rolled on the pitch circle, whose flanks come out as involutes and its root as the trochoids of the tip corners), bounded by envelopes of the tool's faces that the kernel cannot make; its other operations give no such solid"
            .into(),
    ))
}
