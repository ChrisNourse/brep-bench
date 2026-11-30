//! The plate from (−10, −10, 0) to (10, 10, 4) with a round recess of radius 3 sunk 1 into its top
//! about the z axis, grown by 4: every point within 4 of it. The recess fills; over it the grown top
//! dips to a flat floor at z = 7 and the inner side of a tube of radius 4 about the recess's rim.
use crate::bench::{frame, p};
use kentron::boolean;
use kentron::math::Direction;
use kentron::offset::{self, Join};
use kentron::primitives::{Cuboid, Cylinder};
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    let plate = Cuboid::from_corners(p(-10.0, -10.0, 0.0), p(10.0, 10.0, 4.0)).build(m)?;
    // the cutter from the floor at z = 3 to 1 past the top
    let cutter = Cylinder::new(3.0, 2.0).with_frame(frame(p(0.0, 0.0, 3.0), Direction::Z)).build(m)?;
    let recessed = boolean::difference(m, plate, cutter)?;
    offset::shape(m, recessed, 4.0, Join::Arc)
}
