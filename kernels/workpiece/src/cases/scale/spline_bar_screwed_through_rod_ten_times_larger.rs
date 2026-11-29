//! The rod and bar of `swept/spline-bar-screwed-through-rod`, ten times larger: a rod, the cylinder
//! of radius 50 about the z axis from z = 0 to z = 200, threaded by a bar whose section is a closed
//! B-spline curve, carried along a screw.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let rod = rod(s, 2, [0.0, 0.0], 0.0, 200.0, 50.0, 0.0)?;
    let bar = crate::cases::swept::spline_bar_screwed_through_rod::bar(s)?;
    let bar = crate::shared::made(bar.mapped(&|p| p * 10.0, false, 10.0))?;
    // Right-handed about the z axis, rising 60 a turn, from a turn of −90° to one of 1350°.
    let screw = Motion::Screw {
        origin: Point3::ZERO,
        axis: Point3::Z,
        from: (-90f64).to_radians(),
        to: 1350f64.to_radians(),
        rise: 60.0 / std::f64::consts::TAU,
    };
    let groove = kernel(passed(&bar, &screw, "groove"))?;
    apply(Op::Cut, &rod, &groove)
}
