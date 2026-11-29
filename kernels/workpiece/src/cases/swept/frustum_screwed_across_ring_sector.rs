//! A curved block with a helical groove milled through it by a tapered cutter screwed across it.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let sector = ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?;
    // The frustum about the upright line through (10, 0): radius 0.4 at z = −0.6, 1 at z = 1.4.
    let cutter = setup(s.turned(
        [10.0, 0.0, 0.0],
        upright(),
        &[[0.0, -0.6], [0.4, -0.6], [1.0, 1.4], [0.0, 1.4]],
        None,
        None,
    ))?;
    // Right-handed about the z axis, rising 2 a turn, from a turn of −140° to one of +140°.
    let screw = Motion::Screw {
        origin: Point3::ZERO,
        axis: Point3::Z,
        from: (-140f64).to_radians(),
        to: 140f64.to_radians(),
        rise: 2.0 / std::f64::consts::TAU,
    };
    let groove = kernel(passed(&cutter, &screw, "groove"))?;
    apply(Op::Cut, &sector, &groove)
}
