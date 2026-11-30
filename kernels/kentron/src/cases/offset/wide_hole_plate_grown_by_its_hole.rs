//! The plate from (−30, −30, 0) to (30, 30, 4) with a hole of radius 20 drilled through it along
//! the z axis, grown by 20, exactly the hole's radius: the hole closes onto the axis, and over each
//! of its ends the grown face dips in a horn torus about the rim, down to a cusp on the axis.
use crate::bench::{frame, p};
use kentron::boolean;
use kentron::math::Direction;
use kentron::offset::{self, Join};
use kentron::primitives::{Cuboid, Cylinder};
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    let plate = Cuboid::from_corners(p(-30.0, -30.0, 0.0), p(30.0, 30.0, 4.0)).build(m)?;
    // the drill running 1 past both faces
    let drill = Cylinder::new(20.0, 6.0).with_frame(frame(p(0.0, 0.0, -1.0), Direction::Z)).build(m)?;
    let drilled = boolean::difference(m, plate, drill)?;
    offset::shape(m, drilled, 20.0, Join::Arc)
}
