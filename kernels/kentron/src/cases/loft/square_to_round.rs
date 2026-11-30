//! A square-to-round transition: the square −20 ≤ x, y ≤ 20 at z = 0 joined to the circle of
//! radius 15 about the z axis at z = 30, each side of the square by a flat triangle to the
//! point of the circle nearest it, each corner by a piece of an oblique cone (its apex the
//! corner) to the quarter of the circle between the points beside it: the convex hull of the
//! square and the circle.
//!
//! kentron's loft joins its sections edge to edge, so one loft of the square to the circle
//! cannot pair each side with a point and each corner with an arc: each cone is a ruled loft
//! from its corner (a vertex section) to its quarter circle, each triangle is flat, and the
//! hull is sewn from them, the floor and the disc (`shared::loft::square_to_round`).
use crate::shared::loft::square_to_round;
use crate::Refusal;
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    square_to_round(m, 20.0, 15.0, 30.0)
}
