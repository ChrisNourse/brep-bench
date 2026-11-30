//! A plate from the origin to (14, 8, 4), drilled straight down through by two holes of radius
//! 1.25 about (3.5, 4) and (10.5, 4), then cross-drilled along its length by a bore of radius 1.4
//! on the line y = 4.5, z = 2, which crosses each hole off centre. Each drill runs 1 past the
//! faces at both ends.
use crate::bench::{frame, p};
use kentron::boolean;
use kentron::math::Direction;
use kentron::primitives::{Cuboid, Cylinder};
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    let mut plate = Cuboid::from_corners(p(0.0, 0.0, 0.0), p(14.0, 8.0, 4.0)).build(m)?;
    for x in [3.5, 10.5] {
        let hole = Cylinder::new(1.25, 6.0).with_frame(frame(p(x, 4.0, -1.0), Direction::Z)).build(m)?;
        plate = boolean::difference(m, plate, hole)?;
    }
    let bore = Cylinder::new(1.4, 16.0).with_frame(frame(p(-1.0, 4.5, 2.0), Direction::X)).build(m)?;
    boolean::difference(m, plate, bore)
}
