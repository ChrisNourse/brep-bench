//! The ball and the cylinder of `tangent/viviani-common`, a thousand times larger: a ball 20 m
//! across, if a unit is a millimetre.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    // The ball's poles on the y axis and its seam through
    // (−10000, 0, 0); the cylinder's seam on the z axis.
    let poles = rotation_z(std::f64::consts::PI) * rotation_x(-FRAC_PI_2);
    let a = ball(s, [0.0; 3], 10000.0, poles)?;
    let b = rod(
        s,
        2,
        [5000.0, 0.0],
        -12000.0,
        12000.0,
        5000.0,
        std::f64::consts::PI,
    )?;
    apply(Op::Intersect, &a, &b)
}
