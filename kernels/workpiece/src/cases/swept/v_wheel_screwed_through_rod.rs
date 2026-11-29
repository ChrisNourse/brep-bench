//! A rod, the cylinder of radius 5 about the z axis from z = 0 to z = 20, with a helical V groove
//! ground around it by a wheel with a sharp V rim, carried along a screw, as a thread is ground.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let rod = rod(s, 2, [0.0, 0.0], 0.0, 20.0, 5.0, 0.0)?;
    // The triangle (distance from the wheel's axis, height along it) turned about that axis: its
    // tip 10 out, its other corners 7.5 out at ±2.5 tan 30°. The axis then leant to
    // (0, cos h, −sin h), h = atan(2π·4.5/30), and put through (14, 0, 0), the tip toward −x.
    let half = 2.5 * 30f64.to_radians().tan();
    let wheel = setup(s.turned(
        [0.0; 3],
        upright(),
        &[[10.0, 0.0], [7.5, half], [7.5, -half]],
        None,
        None,
    ))?;
    let h = (std::f64::consts::TAU * 4.5 / 30.0).atan();
    let lean = rotation_x(-(FRAC_PI_2 + h));
    let wheel = placed(&wheel, &|p| lean * p + Point3::new(14.0, 0.0, 0.0))?;
    // Right-handed about the z axis, rising 30 a turn, from a turn of −144° to one of +384°.
    let screw = Motion::Screw {
        origin: Point3::ZERO,
        axis: Point3::Z,
        from: (-144f64).to_radians(),
        to: 384f64.to_radians(),
        rise: 30.0 / std::f64::consts::TAU,
    };
    let groove = kernel(passed(&wheel, &screw, "groove"))?;
    apply(Op::Cut, &rod, &groove)
}
