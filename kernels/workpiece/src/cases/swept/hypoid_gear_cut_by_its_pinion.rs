//! The [straight bevel gear](straight-bevel-gear-cut-by-its-pinion.md)'s blank with one tooth space
//! cut by a pinion tooth on a shaft that misses the gear's: shafts square, 12 apart, a 30-tooth
//! gear and a 14-tooth pinion. It is the second of five cases that cut a gear with its mate as the
//! shafts move apart, from bevel to worm.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    Err(Grade::Refused(
        "no sweep of a solid: the tooth space is what the pinion tooth sweeps under the generating motion (turns about two crossed shafts at the gears' ratio), bounded by envelopes of the tool's faces that the kernel cannot make; its other operations give no such solid"
            .into(),
    ))
}
