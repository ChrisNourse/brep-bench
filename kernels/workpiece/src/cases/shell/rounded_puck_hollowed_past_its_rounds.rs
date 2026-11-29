//! A puck: the cylinder of radius 6 on the z axis from z = 0 to z = 10 with both its circular edges
//! rounded to radius 2, each round a quarter of a torus whose tube has radius 2 about the circle of
//! radius 4 at z = 2 or z = 8. Hollow it to walls 3 thick: keep every point within 3 of its outside,
//! leaving a closed cavity, every point at least 3 inside it.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    hollowed(&rounded_puck(s, &[0.0, 10.0])?, 3.0)
}
