//! Two cylinders of radius 7.5 and length 30, united: the first on the z axis from z = −15 to 15,
//! the second with its axis from (−10, −8, 5) running 30 along the direction (6, 3, −1).
use crate::solids::boolean::union;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{make_cylinder_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let upright = make_cylinder_brep(p(0.0, 0.0, -15.0), p(0.0, 0.0, 1.0), 7.5, 30.0)?;
    let along = p(6.0, 3.0, -1.0).normalized().map_err(|_| "the direction (6, 3, −1) has a length")?;
    let askew = make_cylinder_brep(p(-10.0, -8.0, 5.0), along, 7.5, 30.0)?;
    Ok(union(&upright, &askew)?)
}
