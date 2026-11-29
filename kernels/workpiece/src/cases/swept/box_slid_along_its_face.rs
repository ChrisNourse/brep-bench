//! The solid a box fills as it slides along a straight line without turning. The box starts as the
//! box from (0, 0, 0) to (10, 6, 4) and slides along the vector (8, 5, 0), level, ending as the box
//! from (8, 5, 0) to (18, 11, 4). Make the solid of everything the box passes through.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let tool = block(s, [0.0, 0.0, 0.0], [10.0, 6.0, 4.0])?;
    let slide = Motion::Slide {
        by: Point3::new(8.0, 5.0, 0.0),
    };
    kernel(passed(&tool, &slide, "slid"))
}
