//! A cube of side 10 from (−5, −5, −10) to (5, 5, 0), its top face in the plane z = 0, and the
//! half-space above the plane z = y·10⁻⁶. Make the solid common to both.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = block(s, [-5.0, -5.0, -10.0], [5.0, 5.0, 0.0])?;
    // The half space above z = y·10⁻⁶.
    let tilt = rotation_x(libm::atan(1e-6_f64));
    let up = tilt * Point3::Z;
    let b = setup(s.cube((up * 50.0).into(), [200.0, 200.0, 100.0], tilt))?;
    apply(Op::Intersect, &a, &b)
}
