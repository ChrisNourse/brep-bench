//! The plus-shaped plate, its outline a square 3 × 3 with an arm 3 × 3 on each side, extruded 4
//! along +z, shrunk by 1: every point at least 1 from its outside. The convex edges stay sharp; each
//! of the four concave vertical edges becomes a concave quarter cylinder of radius 1.
use crate::Refusal;
use crate::shared::offset::plus_plate;
use kentron::offset::{self, Join};
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    let plate = plus_plate(m, 4.0)?;
    Ok(offset::shape(m, plate, -1.0, Join::Arc)?)
}
