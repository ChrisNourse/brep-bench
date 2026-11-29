//! A block, the box from (0, −5, 0) to (20, 5, 10), with a slot cut across its top by an end mill.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let block = block(s, [0.0, -5.0, 0.0], [20.0, 5.0, 10.0])?;
    // Radius 2 about the upright line through (−5, 0), from z = 7 to z = 15.
    let mill = rod(s, 2, [-5.0, 0.0], 7.0, 15.0, 2.0, 0.0)?;
    let slide = Motion::Slide {
        by: Point3::new(30.0, 0.0, 0.0),
    };
    let slot = kernel(passed(&mill, &slide, "slot"))?;
    apply(Op::Cut, &block, &slot)
}
