//! The square-to-round transition of `loft/square-to-round`, three times larger: the square
//! −60 ≤ x, y ≤ 60 at z = 0 joined to the circle of radius 45 about the z axis at z = 90, each side
//! of the square by a flat triangle to the point of the circle nearest it, each corner by a piece
//! of an oblique cone (its apex the corner) to the quarter of the circle between the points beside
//! it: the convex hull of the square and the circle.
//!
//! As in `loft/square-to-round`, each cone is a ruled loft from its corner to its quarter circle,
//! each triangle is flat, and the hull is sewn from them, the floor and the disc
//! (`shared::loft::square_to_round`).
use crate::shared::loft::square_to_round;
use crate::Refusal;
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    square_to_round(m, 60.0, 45.0, 90.0)
}
