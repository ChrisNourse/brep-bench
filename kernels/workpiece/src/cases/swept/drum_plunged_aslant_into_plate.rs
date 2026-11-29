//! A plate, the box from (0, −5, 0) to (20, 5, 4), with a pocket cut into its underside by a drum
//! pushed up aslant into it, stopping inside.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let plate = block(s, [0.0, -5.0, 0.0], [20.0, 5.0, 4.0])?;
    // Radius 2 about the line y = 0, z = −5, from x = 6 to x = 14.
    let drum = rod(s, 0, [0.0, -5.0], 6.0, 14.0, 2.0, 0.0)?;
    let slide = Motion::Slide { by: Point3::new(0.3, 0.0, (1.0f64 - 0.09).sqrt()) * 8.0 };
    let made = kernel(passed(&drum, &slide, "pocket"))?;
    apply(Op::Cut, &plate, &made)
}
