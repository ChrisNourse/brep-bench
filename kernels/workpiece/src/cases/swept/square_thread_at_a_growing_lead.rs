//! A rod, the cylinder of radius 5 about the z axis from z = 0 to z = 20, threaded by a bar carried
//! along a path whose lead grows as it climbs, as a variable-pitch screw is cut.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    Err(Grade::Refused(
        "the kernel sweeps a solid under a slide, a turn or a screw, or one of those seen from a \
         frame another moves (workpiece_shape::moved::Motion): a turn whose rise grows with the \
         square of the angle, 6s + 0.3s², is none of them, and no screw carries the bar"
            .into(),
    ))
}
