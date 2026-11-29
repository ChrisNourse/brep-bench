//! A block, the box from (−10, −10, −8) to (30, 25, 0), with a groove cut into its top by a bull-
//! nose mill run along a spline that loops over itself, so that the groove crosses itself.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    Err(Grade::Refused(
        "no sweep of a solid: the mill's sweep is its section through its axis swept along the curve with the mill at each end, but the curve turns tighter (radius about 1.79) than the mill (radius 2), so that sweep folds through itself, and the kernel has no way to trim a sweep's fold"
            .into(),
    ))
}
