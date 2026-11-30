//! Two solid cylinders 26 long crossing at right angles, united: the first of radius 2 along the
//! x axis from x = −13 to 13, the second of radius 5.5 parallel to the y axis from y = −13 to 13
//! on the line x = 0, z = 7.499995, so that they overlap only 5·10⁻⁶ deep about (0, 0, 2).
use crate::bench::p;
use kentron::boolean;
use kentron::math::{Direction, Frame};
use kentron::primitives::Cylinder;
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    let along_x = Frame::from_z(p(-13.0, 0.0, 0.0), Direction::X);
    let along_y = Frame::from_z(p(0.0, -13.0, 7.499995), Direction::Y);
    let first = Cylinder::new(2.0, 26.0).with_frame(along_x).build(m)?;
    let second = Cylinder::new(5.5, 26.0).with_frame(along_y).build(m)?;
    boolean::union(m, first, second)
}
