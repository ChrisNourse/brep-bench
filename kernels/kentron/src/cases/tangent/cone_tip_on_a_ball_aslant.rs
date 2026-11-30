//! A solid cone united with a ball: the cone's apex at the origin, its base the disk of radius 5
//! 8 along its axis, which runs from the origin along (1, −0.3, 6); the ball of radius 2 about
//! (0, 0, −2), its top at the origin. They touch there and nowhere else.
use crate::bench::{d, frame, p};
use kentron::boolean;
use kentron::math::Direction;
use kentron::primitives::{Cone, Sphere};
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    // radius 0 at its frame's origin, the apex, and 5 at its top, 8 along the axis
    let cone = Cone::new(0.0, 5.0, 8.0).with_frame(frame(p(0.0, 0.0, 0.0), d(1.0, -0.3, 6.0))).build(m)?;
    let ball = Sphere::new(2.0).with_frame(frame(p(0.0, 0.0, -2.0), Direction::Z)).build(m)?;
    boolean::union(m, cone, ball)
}
