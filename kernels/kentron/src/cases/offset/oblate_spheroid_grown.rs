//! The solid oblate spheroid of `geometry/oblate-spheroid`, (x² + y²)/36 + z²/9 ≤ 1, grown by 1:
//! every point within 1 of it, bounded by the spheroid's surface moved 1 outward along its normals,
//! which is no ellipsoid.
use crate::cases::geometry::oblate_spheroid;
use kentron::offset::{self, Join};
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    let spheroid = oblate_spheroid::build(m)?;
    offset::shape(m, spheroid, 1.0, Join::Arc)
}
