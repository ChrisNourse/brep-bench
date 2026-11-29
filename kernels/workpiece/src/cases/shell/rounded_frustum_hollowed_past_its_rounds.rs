//! A cone frustum on the z axis, from the disk of radius 6 at z = 0 to the disk of radius 3 at z = 6
//! (its side the cone 2r + z = 12), with both rims rounded to radius 1.5, each round a piece of a
//! torus tangent to the flat face and to the cone. Hollow it to walls 2 thick: keep every point within
//! 2 of its outside, leaving a closed cavity, every point at least 2 inside.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    hollowed(&rounded_frustum(s, &[0.0, 6.0])?, 2.0)
}
