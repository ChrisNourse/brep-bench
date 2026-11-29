//! A turned post on the z axis: the cylinder of radius 5 from z = 0 to z = 6, topped by the cone
//! frustum from radius 5 at z = 6 to radius 2 at z = 10 (its side the cone 4r + 3z = 38), joined.
//! The convex edge between the cylinder and the cone, the circle of radius 5 at z = 6, is rounded
//! to radius 1: a piece of a torus tangent to both. Shrink it by 1.5: the solid of every point at
//! least 1.5 from its outside.
use crate::offsets::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let post = turned_z(
        s,
        &[[0.0, 0.0], [5.0, 0.0], [5.0, 6.0], [2.0, 10.0], [0.0, 10.0]],
    )?;
    let rounded = blended(&post, &rim(&post, 5.0, 6.0), &round(1.0), false)?;
    grown(&rounded, -1.5)
}
