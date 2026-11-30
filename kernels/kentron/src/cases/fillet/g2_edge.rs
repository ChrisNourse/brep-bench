//! The box from the origin to (20, 10, 10), the edge where its top meets its end x = 20 blended
//! curvature-continuously by the quartic Bézier on (17, c, 10), (18.5, c, 10), (20, c, 10),
//! (20, c, 8.5) and (20, c, 7) in every plane y = c.
//!
//! Refused, not attempted. kentron's curvature-continuous blend (`blend::fillet_g2`) has one
//! family of sections, Hartmann's order-2 blend section, a rational quintic chosen by its offset
//! and the radius at its middle; with the contacts 3 from the edge and the middle's radius √2 it
//! is not this quartic, so it would build another solid. kentron has no blend along an edge by a
//! given section, and cutting the corner away by the quartic swept along the edge would build
//! the solid round the operation the case asks for.
use crate::Refusal;
use kentron::topology::{Model, Shape};

pub fn build(_m: &mut Model) -> Result<Shape, Refusal> {
    Err("kentron's curvature-continuous blend (blend::fillet_g2) takes Hartmann's order-2 section, a \
         rational quintic, not a given quartic; it has no blend along an edge by a given section"
        .into())
}
