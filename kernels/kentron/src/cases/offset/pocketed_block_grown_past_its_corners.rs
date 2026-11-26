//! The block from (−20, −15, 0) to (20, 15, 10) with a pocket down into its top to a floor at z = 4,
//! the rectangle from (−10, −7) to (10, 7) with its corners rounded to radius 2, grown by 3: every
//! point within 3 of it. In the pocket the rounded corners close up square; over the pocket's rim
//! the grown top dips, in quarter cylinders along the straight rim and the inner side of a tube about
//! each corner's arc.
use crate::Refusal;
use crate::bench::p;
use crate::shared::offset::rounded_box;
use kentron::boolean;
use kentron::offset::{self, Join};
use kentron::primitives::Cuboid;
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    let block = Cuboid::from_corners(p(-20.0, -15.0, 0.0), p(20.0, 15.0, 10.0)).build(m)?;
    // the cutter from the floor to 1 past the top
    let cutter = rounded_box(m, p(-10.0, -7.0, 4.0), p(10.0, 7.0, 11.0), 2.0)?;
    let pocketed = boolean::difference(m, block, cutter)?;
    Ok(offset::shape(m, pocketed, 3.0, Join::Arc)?)
}
