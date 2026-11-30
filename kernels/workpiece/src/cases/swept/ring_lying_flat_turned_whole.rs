//! The solid a ring fills as it is turned a whole turn about an upright line beside it.
use crate::sweeps::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let ring = placed(&torus(s, 3.0, 1.0, 0.0)?, &|p| p + Point3::X * 8.0)?;
    swung(&ring, 0.0, 360.0, "swept")
}
