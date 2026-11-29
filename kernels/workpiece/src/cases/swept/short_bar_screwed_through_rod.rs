//! A rod, the cylinder of radius 5 about the z axis from z = 0 to z = 20, with a thread cut along
//! it by a short bar carried along a screw, so that the bar's corners, and not only its edges,
//! carry the groove's walls.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let rod = rod(s, 2, [0.0, 0.0], 0.0, 20.0, 5.0, 0.0)?;
    let bar = block(s, [4.0, -1.5, -1.0], [12.0, 1.5, 1.0])?;
    // Right-handed about the z axis, rising 6 a turn, from a turn of -90° to one of 1350°.
    let screw = Motion::Screw {
        origin: Point3::ZERO,
        axis: Point3::Z,
        from: (-90f64).to_radians(),
        to: 1350f64.to_radians(),
        rise: 6.0 / std::f64::consts::TAU,
    };
    let groove = kernel(passed(&bar, &screw, "groove"))?;
    apply(Op::Cut, &rod, &groove)
}
