//! The torus and the plane of `tangent/villarceau-half-torus`, ten thousand times larger: a torus
//! 160 m across, if a unit is a millimetre.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    // The tube's section turned from the plane x = 0, on the side
    // y > 0.
    let a = torus(s, 50000.0, 30000.0, FRAC_PI_2)?;
    // The half space above 3x − 4z = 0: a block whose bottom
    // is that plane.
    let tilt = rotation_y(-libm::atan(0.75_f64));
    let up = tilt * Point3::Z;
    let b = setup(s.cube(
        (up * 500000.0).into(),
        [2000000.0, 2000000.0, 1000000.0],
        tilt,
    ))?;
    apply(Op::Cut, &a, &b)
}
