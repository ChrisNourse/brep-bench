//! The rod and groove of `swept/torus-screwed-through-rod`, turned rigidly about the origin so that
//! the rod's axis is no longer a coordinate axis. Write u = (2, −2, 1)/3, v = (2, 1, −2)/3 and w =
//! (1, 2, 2)/3: three unit vectors square to one another, right-handed (u × v = w). The point that
//! case puts at (x, y, z) is here at x·u + y·v + z·w.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    Err(Grade::Refused(
        "no sweep of a solid: the wheel is carried along a screw, and its toroidal surface touches what it sweeps along a curve that is none of its own lines or circles; what it sweeps is bounded by the screw's sweep of that contact curve, an envelope the implementation would have to compute (the kernel sweeps sections along a helix, and no fixed section of the wheel sweeps the same solid)"
            .into(),
    ))
}
