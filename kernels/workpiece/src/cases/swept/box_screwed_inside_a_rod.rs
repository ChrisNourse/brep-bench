//! A rod, the cylinder of radius 5 about the z axis from z = 0 to z = 20, with a sealed helical
//! tunnel inside it: everything a small box passes through as it is carried along a screw wholly
//! within the rod.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let rod = rod(s, 2, [0.0, 0.0], 0.0, 20.0, 5.0, 0.0)?;
    let tool = block(s, [2.5, -0.5, 2.0], [3.5, 0.5, 3.0])?;
    // Right-handed about the z axis, rising 4 a turn, through two turns.
    let screw = Motion::Screw {
        origin: Point3::ZERO,
        axis: Point3::Z,
        from: 0.0,
        to: 720f64.to_radians(),
        rise: 4.0 / std::f64::consts::TAU,
    };
    let tunnel = kernel(passed(&tool, &screw, "tunnel"))?;
    apply(Op::Cut, &rod, &tunnel)
}
