//! The plus-shaped plate, its outline a square 3 × 3 with an arm 3 × 3 on each side, extruded 2
//! along +z, grown by 1: every point within 1 of it. The convex edges become quarter cylinders and
//! the convex corners eighth balls; the four concave vertical edges stay sharp.
use crate::Refusal;
use crate::shared::offset::plus_plate;
use kentron::offset::{self, Join};
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    let plate = plus_plate(m, 2.0)?;
    Ok(offset::shape(m, plate, 1.0, Join::Arc)?)
}
