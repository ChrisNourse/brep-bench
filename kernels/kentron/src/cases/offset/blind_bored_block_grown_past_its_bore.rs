//! The block from (−10, −10, 0) to (10, 10, 10) with a blind bore of radius 3 down its z axis from
//! the top to a flat floor at z = 2, grown by 4: every point within 4 of it, more than the bore's
//! radius: the bore fills, and over its mouth the grown top dips in the inner part of a spindle
//! torus about the rim.
use crate::bench::{frame, p};
use kentron::boolean;
use kentron::math::Direction;
use kentron::offset::{self, Join};
use kentron::primitives::{Cuboid, Cylinder};
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    let block = Cuboid::from_corners(p(-10.0, -10.0, 0.0), p(10.0, 10.0, 10.0)).build(m)?;
    // the drill from the floor to 1 past the top
    let drill = Cylinder::new(3.0, 9.0).with_frame(frame(p(0.0, 0.0, 2.0), Direction::Z)).build(m)?;
    let bored = boolean::difference(m, block, drill)?;
    offset::shape(m, bored, 4.0, Join::Arc)
}
