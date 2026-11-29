//! A solid torus centered on the origin, about the z axis. The circle through the middle of its
//! tube has radius 10, and the tube has radius 2.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    torus(s, 10.0, 2.0, 0.0)
}
