//! A cone frustum on the z axis, from the disk of radius 6 at z = 0 to the disk of radius 3 at z = 6
//! (its side the cone 2r + z = 12), with its bottom rim rounded to radius 1.5, each round a piece of a
//! torus tangent to the flat face and to the cone. Shell it inward to walls 2 thick, open at its top:
//! every point of it within 2 of its faces other than the top.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    shelled(
        &rounded_frustum(s, &[0.0])?,
        2.0,
        &|p| near(p.z, 6.0),
        false,
    )
}
