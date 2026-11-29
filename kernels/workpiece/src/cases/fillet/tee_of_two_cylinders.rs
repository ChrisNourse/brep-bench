//! A tee of two solid cylinders joined: the cross bar, the cylinder of radius 6 about the x axis
//! from x = −20 to x = 20; and the stem, the cylinder of radius 3 about the z axis from z = 0 to z
//! = 15, standing up out of the bar. The stem's side meets the bar's side in a closed saddle-shaped
//! curve, the junction, which rises and falls between z = √27 (over y = ±3) and z = 6 (over x =
//! ±3).
use crate::blends::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let bar = rod(s, 0, [0.0, 0.0], -20.0, 20.0, 6.0, 0.0)?;
    let stem = rod(s, 2, [0.0, 0.0], 0.0, 15.0, 3.0, 0.0)?;
    let tee = apply(Op::Union, &bar, &stem)?;
    let junction = pick(&tee, |_, m, _| {
        near(rho(m), 3.0) && near(libm::hypot(m.y, m.z), 6.0)
    });
    blended(&tee, &junction, &round(1.0), true)
}
