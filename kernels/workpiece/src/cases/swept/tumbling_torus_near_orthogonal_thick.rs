//! The initial torus is centered at (2.02, 0, 1), with axis parallel to z, major radius 1 and tube
//! radius 0.16. The major radius is the radius of the circle through the tube's centers. It is a
//! ring torus, including its interior.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    Err(Grade::Refused(
        "no sweep of a solid: the motion is two turns about skew axes at once, which keeps no line of the torus still, so what it sweeps is bounded by an envelope of no simpler kind (the curves where its surface moves along itself, changing at every instant); the kernel cannot make that envelope and its other operations give no such solid"
            .into(),
    ))
}
