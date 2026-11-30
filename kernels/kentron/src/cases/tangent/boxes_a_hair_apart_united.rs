//! Two blocks united: the first from the origin to (10, 6, 4), the second a copy of it with each
//! face moved by a hair, from 10⁻⁸ to 10⁻⁵, some out and some in: from (−10⁻⁷, 2·10⁻⁷, −10⁻⁵) to
//! (10 + 10⁻⁶, 6 − 10⁻⁸, 4 + 5·10⁻⁸). No face of one lies on a face of the other.
use crate::bench::p;
use kentron::boolean;
use kentron::primitives::Cuboid;
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    let first = Cuboid::from_corners(p(0.0, 0.0, 0.0), p(10.0, 6.0, 4.0)).build(m)?;
    let second = Cuboid::from_corners(p(-1e-7, 2e-7, -1e-5), p(10.0 + 1e-6, 6.0 - 1e-8, 4.0 + 5e-8)).build(m)?;
    boolean::union(m, first, second)
}
