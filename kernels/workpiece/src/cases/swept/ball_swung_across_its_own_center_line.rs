//! The solid a ball fills as it is swung partway about an upright line that passes through it.
use crate::sweeps::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let ball = ball(s, [1.0, 0.0, 0.0], 2.0, ID)?;
    swung(&ball, 0.0, 120.0, "swept")
}
