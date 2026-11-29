//! The common part of two cylinders of radius 3.5 and length 14 crossing at right angles: along
//! the x axis from x = −7 to 7, and parallel to y from y = −7 to 7 on the line x = 0, z = 0.0002.
use crate::solids::boolean::common;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{make_cylinder_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let along_x = make_cylinder_brep(p(-7.0, 0.0, 0.0), p(1.0, 0.0, 0.0), 3.5, 14.0)?;
    let along_y = make_cylinder_brep(p(0.0, -7.0, 0.0002), p(0.0, 1.0, 0.0), 3.5, 14.0)?;
    Ok(common(&along_x, &along_y)?)
}
