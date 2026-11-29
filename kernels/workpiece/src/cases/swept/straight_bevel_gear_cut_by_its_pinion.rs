//! A bevel gear blank with one tooth space cut by a tooth of its pinion turning in mesh with it, as
//! a gear shaper cuts, but on shafts that meet: a 30-tooth gear and a 15-tooth pinion, module 2 at
//! the outer end, the shafts square.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    Err(Grade::Refused(
        "no sweep of a solid: the tooth space is what the pinion tooth sweeps under the generating motion (turns about two meeting shafts at the gears' ratio), bounded by envelopes of the tool's faces that the kernel cannot make; its other operations give no such solid"
            .into(),
    ))
}
