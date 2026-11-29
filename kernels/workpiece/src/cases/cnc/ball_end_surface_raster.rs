//! A plate whose top is finished into a free-form surface by a ball-end mill in raster passes, as a
//! three-axis CAM program does it: the surface sampled along each pass and the tip run straight
//! from point to point. The fourth of the machining cases (`cnc/`): its moves are no longer level,
//! so what the mill sweeps is aslant, and its 944 moves overlap their neighbours across and along
//! the passes, leaving the scallops a ball-end mill leaves between passes. It has no closed form.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    Err(Grade::Refused(
        "the kernel has no sweep of a solid along a path: each of the 944 aslant moves of the \
         ball-end mill would have to be built as the hull of two of its places (a slanted box, \
         tubes and balls, some 3700 solids cut one by one), beyond the time a case is given"
            .into(),
    ))
}
