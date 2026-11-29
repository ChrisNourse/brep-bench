//! A block, the box from (−8, −8, −8) to (8, 8, 0), with a hole bored into its top by a ring pushed
//! straight down into it at a lean, stopping wholly inside it.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    Err(Grade::Refused(
        "no sweep of a solid: the ring leans to the push, and its surface touches what it sweeps along its outer and inner outlines seen along the push, the inner one cusped and folding back on itself; the wall is that curve carried along the push, and the kernel can neither make the curve nor the solid without it"
            .into(),
    ))
}
