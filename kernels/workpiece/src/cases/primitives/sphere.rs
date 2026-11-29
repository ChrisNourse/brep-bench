//! A solid ball of radius 5 centered on the origin.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    ball(s, [0.0; 3], 5.0, ID)
}
