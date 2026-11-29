//! A rod, the cylinder of radius 5 about the z axis from z = 0 to z = 20, grooved all round by a
//! wheel with a sharp V rim turned once round it, as a rod turns in a lathe against a form tool.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let rod = rod(s, 2, [0.0, 0.0], 0.0, 20.0, 5.0, 0.0)?;
    // The triangle (distance from the wheel's axis, height along it) turned about that axis: its
    // tip 10 out, its other corners 7.5 out at ±2.5 tan 30°; the axis then leant to
    // (0, sin 20°, cos 20°) through (14, 0, 10).
    let half = 2.5 * 30f64.to_radians().tan();
    let wheel = setup(s.turned(
        [0.0; 3],
        upright(),
        &[[10.0, 0.0], [7.5, half], [7.5, -half]],
        None,
        None,
    ))?;
    let lean = rotation_x((-20f64).to_radians());
    let wheel = placed(&wheel, &|p| lean * p + Point3::new(14.0, 0.0, 10.0))?;
    let turn = Motion::turn(Point3::ZERO, Point3::Z, 0.0, std::f64::consts::TAU);
    let groove = kernel(passed(&wheel, &turn, "groove"))?;
    apply(Op::Cut, &rod, &groove)
}
