//! The L-shaped plate, the outline through (0, 0), (20, 0), (20, 5), (5, 5), (5, 15) and (0, 15)
//! extruded 8 along +z, its concave edge along (5, 5) rounded to radius 4, grown by 5: every point
//! within 5 of it. Within its height the round closes up to a sharp inside corner; above and below
//! it, the grown surface over the inside corner is a tube of radius 5 about the round's arcs.
use crate::Refusal;
use crate::bench::p;
use crate::shared::offset::{l_plate, rounded};
use kentron::offset::{self, Join};
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    let plate = l_plate(m)?;
    let filleted = rounded(m, plate, &[p(5.0, 5.0, 4.0)], 4.0)?;
    Ok(offset::shape(m, filleted, 5.0, Join::Arc)?)
}
