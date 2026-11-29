//! A rod, the cylinder of radius 5 about the z axis from z = 0 to z = 20, threaded by the flat end
//! of an end mill that points at the rod's axis, carried along a screw.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let rod = rod(s, 2, [0.0, 0.0], 0.0, 20.0, 5.0, 0.0)?;
    let mill = rod_x(s)?;
    // Right-handed about the z axis, rising 6 a turn, from a turn of −90° to one of 1350°.
    let screw = Motion::Screw {
        origin: Point3::ZERO,
        axis: Point3::Z,
        from: (-90f64).to_radians(),
        to: 1350f64.to_radians(),
        rise: 6.0 / std::f64::consts::TAU,
    };
    let groove = kernel(passed(&mill, &screw, "groove"))?;
    apply(Op::Cut, &rod, &groove)
}

/// The mill: radius 1.2 about the x axis, from x = 4 to x = 12.
fn rod_x(s: &mut Scene) -> Built {
    rod(s, 0, [0.0, 0.0], 4.0, 12.0, 1.2, 0.0)
}
