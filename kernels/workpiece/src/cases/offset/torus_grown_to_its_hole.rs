//! A solid torus about the z axis, centered on the origin, whose tube has radius 2 about a middle
//! circle of radius 4, as in `offset/torus-grown-past-its-hole`. Grow it by 2: the solid of every
//! point within 2 of the torus.
use crate::offsets::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    grown(&torus(s, 4.0, 2.0, 0.0)?, 2.0)
}
