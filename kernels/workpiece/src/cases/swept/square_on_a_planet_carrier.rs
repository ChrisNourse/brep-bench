//! The solid a square bar fills as it is carried round on a planet, turning about its own center
//! against the carrier as a planet gear does.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    Err(Grade::Refused(
        "no sweep of a solid: the square turns against its carrier, a planar motion under which its region is bounded by envelopes of its sides and by the trochoids its corners trace; the kernel cannot make those curves and its other operations give no such solid"
            .into(),
    ))
}
