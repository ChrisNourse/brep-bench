//! A ball of radius 10 about the origin less a ball of radius 0.8 whose centre is 10.4 from the
//! origin at height 5.501, on the half-plane at 120° from +x toward +y: one dimple. Each ball's
//! poles are on the vertical through its centre; the circle where the spheres meet passes about
//! 0.00009 from the small ball's lower pole.
use crate::bench::{frame, p};
use kentron::boolean;
use kentron::math::Direction;
use kentron::primitives::Sphere;
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    let ball = Sphere::new(10.0).build(m)?;
    let height = 5.501;
    let rho = (10.4f64 * 10.4 - height * height).sqrt();
    let (sin, cos) = 120f64.to_radians().sin_cos();
    let cutter = Sphere::new(0.8).with_frame(frame(p(rho * cos, rho * sin, height), Direction::Z)).build(m)?;
    boolean::difference(m, ball, cutter)
}
