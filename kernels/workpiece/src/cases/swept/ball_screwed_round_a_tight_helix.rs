//! The solid a ball fills as its center runs along a helix whose curvature is tighter than the
//! ball, so that the tube about the helix folds through itself.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    Err(Grade::Refused(
        "no sweep of a solid: the ball's sweep is the tube about its center's helix with a ball at each end, but the helix turns tighter (radius of curvature about 1.65) than the ball (radius 2), so the kernel's sweep of the ball's section along it folds through itself, and the kernel has no way to trim a sweep's fold to the part that bounds it"
            .into(),
    ))
}
