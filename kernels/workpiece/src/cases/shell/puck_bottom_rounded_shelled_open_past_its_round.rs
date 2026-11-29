//! A puck: the cylinder of radius 6 on the z axis from z = 0 to z = 10 with its bottom edge rounded
//! to radius 2, the round a quarter of a torus whose tube has radius 2 about the circle of radius 4 at
//! z = 2 (the top edge is left sharp). Shell it inward to walls 3 thick, open at its top: every point
//! of it within 3 of its faces other than the top.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    shelled(&rounded_puck(s, &[0.0])?, 3.0, &|p| near(p.z, 10.0), false)
}
