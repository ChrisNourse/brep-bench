//! A solid horn torus centered on the origin, about the z axis: the circle through the middle of
//! its tube has radius 5, and the tube has radius 5 too. It is every point within 5 of that circle,
//! the disk (x − 5)² + z² ≤ 25 of the xz plane turned a whole turn about the z axis.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    torus(s, 5.0, 5.0, 0.0)
}
