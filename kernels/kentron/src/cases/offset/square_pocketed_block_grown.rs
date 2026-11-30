//! The block from (0, 0, 0) to (20, 20, 6) with the square pocket from (6, 6) to (14, 14) down
//! into its top to a floor at z = 3, grown by 1: every point within 1 of it. The pocket's floor
//! rises to z = 4 and its walls come in 1, its concave edges sharp; its rims, convex, become
//! quarter cylinders, which meet in a sharp crease over each of its corners.
use crate::bench::p;
use kentron::boolean;
use kentron::offset::{self, Join};
use kentron::primitives::Cuboid;
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    let block = Cuboid::from_corners(p(0.0, 0.0, 0.0), p(20.0, 20.0, 6.0)).build(m)?;
    // the cutter from the floor to 1 past the top
    let cutter = Cuboid::from_corners(p(6.0, 6.0, 3.0), p(14.0, 14.0, 7.0)).build(m)?;
    let pocketed = boolean::difference(m, block, cutter)?;
    offset::shape(m, pocketed, 1.0, Join::Arc)
}
