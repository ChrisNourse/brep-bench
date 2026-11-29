//! The solid of `swept/ball-screwed-round-a-tight-helix`, turned rigidly about the origin so that
//! its axis is no longer a coordinate axis. Write u = (2, −2, 1)/3, v = (2, 1, −2)/3 and w = (1, 2,
//! 2)/3: three unit vectors square to one another, right-handed (u × v = w). The point that case
//! puts at (x, y, z) is here at x·u + y·v + z·w.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    Err(Grade::Refused(
        "no sweep of a solid: the ball's sweep is the tube about its center's helix with a ball at each end, but the helix turns tighter (radius of curvature about 1.65) than the ball (radius 2), so the kernel's sweep of the ball's section along it folds through itself, and the kernel has no way to trim a sweep's fold to the part that bounds it"
            .into(),
    ))
}
