//! A plate, the box from (−15, −15, 0) to (15, 15, 4), with a hole punched through it by a tilted
//! box pushed aslant wholly through it.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let plate = block(s, [-15.0, -15.0, 0.0], [15.0, 15.0, 4.0])?;
    let axes = [
        Point3::new(2.0, 1.0, 2.0) / 3.0,
        Point3::new(-2.0, 2.0, 1.0) / 3.0,
        Point3::new(1.0, 2.0, -2.0) / 3.0,
    ];
    let tool = box_along(s, Point3::new(-2.0, -1.0, -8.0), axes, [2.0, 1.5, 1.0])?;
    let slide = Motion::Slide {
        by: Point3::new(4.0, 2.0, 18.0),
    };
    let hole = kernel(passed(&tool, &slide, "hole"))?;
    apply(Op::Cut, &plate, &hole)
}
