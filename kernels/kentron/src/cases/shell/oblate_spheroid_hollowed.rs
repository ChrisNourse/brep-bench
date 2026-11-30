//! The solid oblate spheroid of `geometry/oblate-spheroid`, (x² + y²)/36 + z²/9 ≤ 1, hollowed to a
//! closed wall 1 thick with no opening: its surface the outside, and inside a cavity bounded by that
//! surface moved 1 inward along its normals, which is no ellipsoid.
use crate::Refusal;
use crate::cases::geometry::oblate_spheroid;
use crate::shared::shell;
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    let spheroid = oblate_spheroid::build(m)?;
    shell::hollowed(m, spheroid, 1.0)
}
