//! The solid a rod fills as it is spun partway about an upright line that passes through it.
use crate::sweeps::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let rod = rod(s, 0, [0.0, 0.0], -3.0, 5.0, 0.5, 0.0)?;
    swung(&rod, 0.0, 120.0, "swept")
}
