//! Make two swept solids A and B from the same torus: center (3, 0, 2), axis parallel to z, major
//! radius 1, tube radius 0.22, including its interior.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    Err(Grade::Refused(
        "no sweep of a solid: each operand is a torus swept by two turns about skew axes at once, bounded by an envelope of no simpler kind that the kernel cannot make (and its other operations give no such solid), so neither operand of the boolean can be built"
            .into(),
    ))
}
