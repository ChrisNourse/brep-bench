//! Two cylinders 26 long crossing at right angles, united: radius 2 along the x axis from x = −13
//! to 13, and radius 5.5 parallel to y from y = −13 to 13 on the line x = 0, z = 7.499995.
use crate::solids::boolean::union;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{make_cylinder_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let along_x = make_cylinder_brep(p(-13.0, 0.0, 0.0), p(1.0, 0.0, 0.0), 2.0, 26.0)?;
    let along_y = make_cylinder_brep(p(0.0, -13.0, 7.499995), p(0.0, 1.0, 0.0), 5.5, 26.0)?;
    Ok(union(&along_x, &along_y)?)
}
