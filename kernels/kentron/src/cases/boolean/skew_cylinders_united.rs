//! Two solid cylinders of radius 7.5 and length 30, united: the first on the z axis from
//! z = −15 to z = 15, the second about the axis from (−10, −8, 5) along (6, 3, −1), askew to the
//! first. They meet only wall to wall.
use crate::bench::{d, frame, p};
use kentron::boolean;
use kentron::math::Direction;
use kentron::primitives::Cylinder;
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    let upright = Cylinder::new(7.5, 30.0).with_frame(frame(p(0.0, 0.0, -15.0), Direction::Z)).build(m)?;
    let askew = Cylinder::new(7.5, 30.0).with_frame(frame(p(-10.0, -8.0, 5.0), d(6.0, 3.0, -1.0))).build(m)?;
    boolean::union(m, upright, askew)
}
