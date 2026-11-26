//! The ball and the cylinder of `tangent/viviani-common`, a thousand times larger: a ball of radius
//! 10000 about the origin and a solid cylinder of radius 5000 about the line x = 5000, y = 0, from
//! z = −12000 to z = 12000, whose wall touches the sphere from inside at (10000, 0, 0).
//! Their common part, bounded where the two meet by Viviani's figure-eight curve. The ball's poles are on the y axis and its seam through (−10000, 0, 0); the cylinder's
//! seam is on the z axis, all away from the curve's crossing.
use crate::shared::tangent::viviani_scaled;
use kentron::boolean;
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    let (ball, cylinder) = viviani_scaled(m, 1000.0)?;
    boolean::intersection(m, ball, cylinder)
}
