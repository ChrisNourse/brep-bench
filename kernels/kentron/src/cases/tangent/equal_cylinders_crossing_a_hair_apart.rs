//! Two solid cylinders of radius 3.5 and length 14 crossing at right angles, their axes 2·10⁻⁴
//! apart: the first along the x axis from x = −7 to 7, the second parallel to the y axis from
//! y = −7 to 7 on the line x = 0, z = 0.0002. Their common part.
use crate::bench::p;
use kentron::boolean;
use kentron::math::{Direction, Frame};
use kentron::primitives::Cylinder;
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    let along_x = Frame::from_z(p(-7.0, 0.0, 0.0), Direction::X);
    let along_y = Frame::from_z(p(0.0, -7.0, 0.0002), Direction::Y);
    let first = Cylinder::new(3.5, 14.0).with_frame(along_x).build(m)?;
    let second = Cylinder::new(3.5, 14.0).with_frame(along_y).build(m)?;
    boolean::intersection(m, first, second)
}
