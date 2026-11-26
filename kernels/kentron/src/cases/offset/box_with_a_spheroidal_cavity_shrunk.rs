//! The cube from (−10, −10, −10) to (10, 10, 10) with the oblate spheroid of
//! `geometry/oblate-spheroid`, (x² + y²)/36 + z²/9 ≤ 1, taken out of its middle as a closed cavity,
//! shrunk by 1: every point at least 1 from its boundary. The cube shrinks, its edges sharp; the
//! cavity grows to the spheroid's surface moved 1 outward along its normals.
use crate::bench::p;
use crate::cases::geometry::oblate_spheroid;
use kentron::boolean;
use kentron::offset::{self, Join};
use kentron::primitives::Cuboid;
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    let cube = Cuboid::from_corners(p(-10.0, -10.0, -10.0), p(10.0, 10.0, 10.0)).build(m)?;
    let spheroid = oblate_spheroid::build(m)?;
    let hollow = boolean::difference(m, cube, spheroid)?;
    offset::shape(m, hollow, -1.0, Join::Arc)
}
