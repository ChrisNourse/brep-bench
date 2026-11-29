//! A curved block with a notch cut into it by a small bar swung partway into it.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let sector = ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?;
    let bar = block(s, [10.0, -0.5, -0.6], [11.0, 0.5, 0.6])?;
    let turn = Motion::turn(
        Point3::ZERO,
        Point3::Z,
        (-140f64).to_radians(),
        30f64.to_radians(),
    );
    let notch = kernel(passed(&bar, &turn, "notch"))?;
    apply(Op::Cut, &sector, &notch)
}
