//! The U-shaped plate, the square 9 × 9 with a slot 3 wide cut 6 deep into it from the side y = 9,
//! extruded 2 along +z, grown by 1: every point within 1 of it. The convex edges become quarter
//! cylinders and the convex corners eighth balls; the slot's two concave vertical edges stay sharp.
use crate::Refusal;
use crate::shared::shell::plate;
use kentron::offset::{self, Join};
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    let outline = [(0.0, 0.0), (9.0, 0.0), (9.0, 9.0), (6.0, 9.0), (6.0, 3.0), (3.0, 3.0), (3.0, 9.0), (0.0, 9.0)];
    let u = plate(m, &outline, 2.0)?;
    Ok(offset::shape(m, u, 1.0, Join::Arc)?)
}
