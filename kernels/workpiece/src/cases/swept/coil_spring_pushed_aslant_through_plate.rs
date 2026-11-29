//! A plate, the box from (−15, −15, 0) to (15, 15, 4), with a hole punched through it by a coil
//! spring pushed aslant wholly through it. The tool is itself a swept solid.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    Err(Grade::Refused(
        "no sweep of a solid: the spring, itself the tube about a helix, is pushed aslant: each level of the plate loses the spring's shadow along the push, bounded by the curves its coils' outlines draw (trochoid-like curves of no closed form), which the kernel cannot make; it has no sweep of a solid along a line"
            .into(),
    ))
}
