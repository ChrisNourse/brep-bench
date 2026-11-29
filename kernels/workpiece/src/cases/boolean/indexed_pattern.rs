//! A round disk of radius 20 on the z axis, from z = −5 to z = 0. Six round holes of radius 2 go
//! straight through it along z, their axes on the circle of radius 12 about the z axis: the first
//! at (12, 0), and each of the others the first turned about the z axis by 60°, 120°, 180°, 240°
//! and 300°. Cut them one after another, each hole its own cut. If you cut a hole with a cylinder,
//! make it run past both faces of the disk.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let mut disk = rod(s, 2, [0.0, 0.0], -5.0, 0.0, 20.0, 0.0)?;
    for k in 0..6 {
        let (sin, cos) = libm::sincos((f64::from(k) * 60.0_f64).to_radians());
        let drill = rod(s, 2, [12.0 * cos, 12.0 * sin], -6.0, 1.0, 2.0, 0.0)?;
        disk = apply(Op::Cut, &disk, &drill)?;
    }
    Ok(disk)
}
