//! A ring with a channel cut inside it by a drum leaning across a turn.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    // The ring between radii 3 and 8 about the z axis, from z = −2.5 to 2.5.
    let (start, pieces) = rectangle(3.0, -2.5, 8.0, 2.5);
    let ring = turned_through([0.0, 0.0], start, &pieces, 0.0, 360.0)?;
    // Radius 1, length 3, its axis along (sin 25°, 0, cos 25°) through its middle (5, 1.2, 0).
    let lean = rotation_y(25f64.to_radians());
    let base = Point3::new(5.0, 1.2, 0.0) - lean * Point3::Z * 1.5;
    let drum = setup(s.cylinder(base.to_array(), 1.0, 3.0, lean))?;
    let turn = Motion::turn(Point3::ZERO, Point3::Z, 0.0, 100f64.to_radians());
    let channel = kernel(passed(&drum, &turn, "channel"))?;
    apply(Op::Cut, &ring, &channel)
}
