//! The rod and tunnel of `swept/box-screwed-inside-a-rod`, a hundred times larger, 2 m long if a
//! unit is a millimetre: a rod, the cylinder of radius 500 about the z axis from z = 0 to z = 2000,
//! with a sealed helical tunnel inside it: everything a box passes through as it is carried along a
//! screw wholly within the rod.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let rod = rod(s, 2, [0.0, 0.0], 0.0, 2000.0, 500.0, 0.0)?;
    let tool = block(s, [250.0, -50.0, 200.0], [350.0, 50.0, 300.0])?;
    // Right-handed about the z axis, rising 400 a turn, through two turns.
    let screw = Motion::Screw {
        origin: Point3::ZERO,
        axis: Point3::Z,
        from: 0.0,
        to: 720f64.to_radians(),
        rise: 400.0 / std::f64::consts::TAU,
    };
    let tunnel = kernel(passed(&tool, &screw, "tunnel"))?;
    apply(Op::Cut, &rod, &tunnel)
}
