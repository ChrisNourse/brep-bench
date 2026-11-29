//! A curved block, grooved by a cutter turned past it about the block's own axis.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let sector = ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?;
    // Radii 2.5 and 2 about (5, 0, 0), its axis leaning from z toward +y by 25°.
    let ring = torus(s, 2.5, 2.0, 0.0)?;
    let lean = rotation_x((-25f64).to_radians());
    let cutter = placed(&ring, &|p| lean * p + Point3::new(5.0, 0.0, 0.0))?;
    let turn = Motion::turn(
        Point3::ZERO,
        Point3::Z,
        (-140f64).to_radians(),
        140f64.to_radians(),
    );
    let groove = kernel(passed(&cutter, &turn, "groove"))?;
    apply(Op::Cut, &sector, &groove)
}
