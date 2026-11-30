//! The plate from (−20, −15, 0) to (20, 15, 4) with a window through it, the rectangle from
//! (−10, −7) to (10, 7) with its corners rounded to radius 2, grown by 3: every point within 3 of
//! it. Within the plate the window narrows to the rectangle from (−7, −4) to (7, 4), its corners
//! square; over and under it the grown faces round its rim, its corners in a tube about each arc.
use crate::Refusal;
use crate::bench::p;
use crate::shared::offset::rounded_box;
use kentron::boolean;
use kentron::offset::{self, Join};
use kentron::primitives::Cuboid;
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    let plate = Cuboid::from_corners(p(-20.0, -15.0, 0.0), p(20.0, 15.0, 4.0)).build(m)?;
    // the punch running 1 past both faces
    let punch = rounded_box(m, p(-10.0, -7.0, -1.0), p(10.0, 7.0, 5.0), 2.0)?;
    let windowed = boolean::difference(m, plate, punch)?;
    Ok(offset::shape(m, windowed, 3.0, Join::Arc)?)
}
