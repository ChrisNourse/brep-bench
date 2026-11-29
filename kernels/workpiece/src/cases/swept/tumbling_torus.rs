//! The solid a torus fills as it tumbles: it turns about one axis while being watched from a frame
//! that turns about another.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    Err(Grade::Refused(
        "no sweep of a solid: the motion is two turns about skew axes at once, which keeps no line of the torus still, so what it sweeps is bounded by an envelope of no simpler kind (the curves where its surface moves along itself, changing at every instant); the kernel cannot make that envelope and its other operations give no such solid"
            .into(),
    ))
}
