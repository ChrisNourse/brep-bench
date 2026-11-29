//! A curved block with a helical groove milled through it by a drum leaning to the screw that
//! carries it.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let sector = ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?;
    // Radius 0.8, length 3, its axis through (10, 0, 0) along (0, sin 25°, cos 25°).
    let lean = rotation_x((-25f64).to_radians());
    let base = Point3::new(10.0, 0.0, 0.0) - lean * Point3::Z * 1.5;
    let drum = setup(s.cylinder(base.to_array(), 0.8, 3.0, lean))?;
    // Right-handed about the z axis, rising 1 a turn, from a turn of −140° to one of +140°.
    let screw = Motion::Screw {
        origin: Point3::ZERO,
        axis: Point3::Z,
        from: (-140f64).to_radians(),
        to: 140f64.to_radians(),
        rise: 1.0 / std::f64::consts::TAU,
    };
    let groove = kernel(passed(&drum, &screw, "groove"))?;
    apply(Op::Cut, &sector, &groove)
}
