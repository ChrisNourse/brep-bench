//! A rod, the cylinder of radius 5 about the z axis from z = 0 to z = 20, with a helical groove
//! ground around it by a wheel shaped as a flattened spheroid, carried along a screw.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let rod = rod(s, 2, [0.0, 0.0], 0.0, 20.0, 5.0, 0.0)?;
    // The spheroid of semi-axes 6, 6 and 1.5 (short along z), its short axis then turned to
    // (0, cos h, −sin h), h = atan(2π·4.75/30), and its center put at (10.5, 0, 0). (The ball's
    // seam turned off the plane x = 10.5 the wheel is symmetric about, where the contact
    // crosses it at its pole.)
    let unit = ball(s, [0.0; 3], 1.0, rotation_z(1.0))?;
    let flat = crate::shared::made(unit.mapped(&|p| p * Point3::new(6.0, 6.0, 1.5), false, 6.0))?;
    let h = (std::f64::consts::TAU * 4.75 / 30.0).atan();
    let lean = rotation_x(-(FRAC_PI_2 + h));
    let wheel = placed(&flat, &|p| lean * p + Point3::new(10.5, 0.0, 0.0))?;
    // Right-handed about the z axis, rising 30 a turn, from a turn of −90° to one of +330°.
    let screw = Motion::Screw {
        origin: Point3::ZERO,
        axis: Point3::Z,
        from: (-90f64).to_radians(),
        to: 330f64.to_radians(),
        rise: 30.0 / std::f64::consts::TAU,
    };
    let groove = kernel(passed(&wheel, &screw, "groove"))?;
    apply(Op::Cut, &rod, &groove)
}
