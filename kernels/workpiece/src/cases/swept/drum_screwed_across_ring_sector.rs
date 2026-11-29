//! A curved block with a helical groove milled through it by a drum screwed across it, as an end
//! mill mills a helical groove.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let sector = ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?;
    // Radius 1 about the upright line through (10, 0), from z = −0.5 to z = 0.5.
    let drum = rod(s, 2, [10.0, 0.0], -0.5, 0.5, 1.0, 0.0)?;
    // Right-handed about the z axis, rising 0.5 a turn, from a turn of −140° to one of +140°.
    let screw = Motion::Screw {
        origin: Point3::ZERO,
        axis: Point3::Z,
        from: (-140f64).to_radians(),
        to: 140f64.to_radians(),
        rise: 0.5 / std::f64::consts::TAU,
    };
    let groove = kernel(passed(&drum, &screw, "groove"))?;
    apply(Op::Cut, &sector, &groove)
}
