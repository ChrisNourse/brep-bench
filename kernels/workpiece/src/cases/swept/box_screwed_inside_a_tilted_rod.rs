//! The rod and tunnel of `swept/box-screwed-inside-a-rod`, turned rigidly about the origin so that
//! the rod's axis is no longer a coordinate axis. Write u = (2, −2, 1)/3, v = (2, 1, −2)/3 and w =
//! (1, 2, 2)/3: three unit vectors square to one another, right-handed (u × v = w). The point that
//! case puts at (x, y, z) is here at x·u + y·v + z·w.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let (u, v, w) = (
        Point3::new(2.0, -2.0, 1.0) / 3.0,
        Point3::new(2.0, 1.0, -2.0) / 3.0,
        Point3::new(1.0, 2.0, 2.0) / 3.0,
    );
    let tilt = |p: Point3| u * p.x + v * p.y + w * p.z;
    let rod = rod(s, 2, [0.0, 0.0], 0.0, 20.0, 5.0, 0.0)?;
    let rod = placed(&rod, &tilt)?;
    let tool = block(s, [2.5, -0.5, 2.0], [3.5, 0.5, 3.0])?;
    let tool = placed(&tool, &tilt)?;
    // Right-handed about w, rising 4 a turn along it, through two turns.
    let screw = Motion::Screw {
        origin: Point3::ZERO,
        axis: w,
        from: 0.0,
        to: 720f64.to_radians(),
        rise: 4.0 / std::f64::consts::TAU,
    };
    let tunnel = kernel(passed(&tool, &screw, "tunnel"))?;
    apply(Op::Cut, &rod, &tunnel)
}
