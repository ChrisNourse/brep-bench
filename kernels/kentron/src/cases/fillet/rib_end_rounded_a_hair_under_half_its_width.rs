//! A rib, the block from the origin to (4, 8, 5), the two upright edges of its end face y = 8
//! rounded each to radius 1.99999995, 5·10⁻⁸ under half its width: of the end there is left a
//! strip 10⁻⁷ wide between the two rounds.
use crate::bench::{edge_through, p};
use crate::Refusal;
use kentron::blend;
use kentron::primitives::Cuboid;
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    let rib = Cuboid::from_corners(p(0.0, 0.0, 0.0), p(4.0, 8.0, 5.0)).build(m)?;
    let left = edge_through(m, rib, p(0.0, 8.0, 2.5))?;
    let right = edge_through(m, rib, p(4.0, 8.0, 2.5))?;
    Ok(blend::fillet(m, rib, &[left, right], 1.99999995)?)
}
