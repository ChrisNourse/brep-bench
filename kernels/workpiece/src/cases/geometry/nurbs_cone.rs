//! A solid cone standing on the disk of radius 5 about the z axis in the plane z = 0, its apex at
//! (0, 0, 10), whose side is one rational B-spline surface (a NURBS) with a pole at the apex,
//! closed by a flat disk at its base.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    handmade(hand::cone(5.0, 10.0))
}
