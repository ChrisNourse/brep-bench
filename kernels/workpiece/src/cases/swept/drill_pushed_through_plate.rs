//! A plate, the box from (0, −5, 0) to (20, 5, 4), with a hole bored through it by a drill.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let plate = block(s, [0.0, -5.0, 0.0], [20.0, 5.0, 4.0])?;
    // About the upright line through (10, 0): a cylinder of radius 2 from where the cone of 118°
    // with its point at (10, 0, 6) widens to it, up to z = 14.
    let rim = 2.0 / 59f64.to_radians().tan();
    let drill = setup(s.turned(
        [10.0, 0.0, 6.0],
        upright(),
        &[[0.0, 0.0], [2.0, rim], [2.0, 8.0], [0.0, 8.0]],
        None,
        None,
    ))?;
    let slide = Motion::Slide {
        by: Point3::new(0.0, 0.0, -20.0),
    };
    let hole = kernel(passed(&drill, &slide, "hole"))?;
    apply(Op::Cut, &plate, &hole)
}
