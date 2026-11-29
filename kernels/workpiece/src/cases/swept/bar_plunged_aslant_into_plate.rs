//! A plate, the box from (0, −5, 0) to (20, 5, 4), with a pocket cut into its underside by a bar
//! pushed up aslant into it, stopping halfway through.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let plate = block(s, [0.0, -5.0, 0.0], [20.0, 5.0, 4.0])?;
    // The square prism 6 ≤ x ≤ 14, |y| + |z + 6| ≤ 1: a box turned 45° about x.
    let side = std::f64::consts::SQRT_2;
    let bar = setup(s.cube(
        [10.0, 0.0, -6.0],
        [8.0, side, side],
        rotation_x(45f64.to_radians()),
    ))?;
    let lean = 0.3_f64;
    let slide = Motion::Slide {
        by: Point3::new(lean, 0.0, (1.0 - lean * lean).sqrt()) * 8.0,
    };
    let pocket = kernel(passed(&bar, &slide, "pocket"))?;
    apply(Op::Cut, &plate, &pocket)
}
