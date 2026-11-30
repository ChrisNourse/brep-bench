//! A coil: the disk of radius 0.5 about (7, 0, 0.75) in the plane y = 0, carried along a screw
//! about the z axis, turning right-handed (from +x toward +y) through two whole turns and rising
//! 2.5 each turn, so that it stays in the half-plane through the z axis it starts in at every
//! moment of the turn. The coil is a tube of round section 0.5 in radius wound twice round the z
//! axis at radius 7, from the disk at the start to the same disk raised 5, its flat ends. Its turns
//! stand 2.5 apart, more than the tube is thick, so they never touch.
use crate::prelude::*;
use crate::sweeps::screwed_outline;

pub fn build(s: &mut Scene) -> Built {
    let disk = workpiece_shape::arcs::ellipse(
        Point3::new(7.0, 0.0, 0.75),
        Point3::X * 0.5,
        Point3::Z * 0.5,
        std::f64::consts::TAU,
    );
    let coil = screwed_outline("coil", &[disk], 2.5, 0.0, 720.0)?;
    let rod = rod_along(s, [2.5, -6.5, 0.5], [-1.0, 2.5, 1.0], 15.0, 2.0)?;
    apply(Op::Union, &coil, &rod)
}
