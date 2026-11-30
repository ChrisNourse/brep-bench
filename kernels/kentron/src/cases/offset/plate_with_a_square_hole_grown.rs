//! The plate from (0, 0, 0) to (10, 10, 2) with the square hole from (3, 3) to (7, 7) through it,
//! grown by 1: every point within 1 of it. The convex edges become quarter cylinders, the outer
//! corners eighth balls; the hole's four vertical edges are concave and stay sharp.
use crate::bench::p;
use kentron::boolean;
use kentron::offset::{self, Join};
use kentron::primitives::Cuboid;
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    let plate = Cuboid::from_corners(p(0.0, 0.0, 0.0), p(10.0, 10.0, 2.0)).build(m)?;
    // the punch running 1 past both faces
    let punch = Cuboid::from_corners(p(3.0, 3.0, -1.0), p(7.0, 7.0, 3.0)).build(m)?;
    let holed = boolean::difference(m, plate, punch)?;
    offset::shape(m, holed, 1.0, Join::Arc)
}
