//! A solid torus about the z axis, its tube of radius 2 about a middle circle of radius 4, grown
//! by 2: every point within 4 of the middle circle, the horn torus that just closes the hole, its
//! surface meeting itself at the origin.
use kentron::offset::{self, Join};
use kentron::primitives::Torus;
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> kentron::Result<Shape> {
    let torus = Torus::new(4.0, 2.0).build(m)?;
    offset::shape(m, torus, 2.0, Join::Arc)
}
