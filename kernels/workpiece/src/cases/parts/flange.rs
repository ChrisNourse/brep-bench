//! A round mounting flange on the z axis, its base on the plane z = 0:
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let plate = rod(s, 2, [0.0, 0.0], 0.0, 6.0, 32.0, 0.0)?;
    let hub = rod(s, 2, [0.0, 0.0], 6.0, 16.0, 15.0, 0.0)?;
    let bore = rod(s, 2, [0.0, 0.0], -1.0, 17.0, 8.0, 0.0)?;
    let mut flange = apply(Op::Cut, &apply(Op::Union, &plate, &hub)?, &bore)?;
    for k in 0..6 {
        let (sin, cos) = libm::sincos((f64::from(k) * 60.0_f64).to_radians());
        let drill = rod(s, 2, [24.0 * cos, 24.0 * sin], -1.0, 7.0, 3.0, 0.0)?;
        flange = apply(Op::Cut, &flange, &drill)?;
    }
    Ok(flange)
}
