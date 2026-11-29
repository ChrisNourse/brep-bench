//! A solid torus about the z axis, centered on the origin: the circle through the middle of its
//! tube has radius 5, and the tube has radius 3. Cut it by the plane 3x − 4z = 0, the plane through
//! the y axis that rises 3 in z for every 4 in x, and keep what lies on and below it: every point
//! of the torus with z ≤ 3x/4. If you cut with a block or a half-space, make it reach past the
//! torus.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = torus(s, 5.0, 3.0, 0.0)?;
    // The half space above 3x − 4z = 0: a block whose bottom
    // is that plane.
    let tilt = rotation_y(-libm::atan(0.75_f64));
    let up = tilt * Point3::Z;
    let b = setup(s.cube((up * 50.0).into(), [200.0, 200.0, 100.0], tilt))?;
    apply(Op::Cut, &a, &b)
}
