//! The block from (−10, −10, −4) to (10, 10, 0) united with a solid cone, its apex at the origin on
//! the block's top and its base the disk of radius 3 at 3 along its axis (1, 0.3, 3).
use crate::solids::boolean::union;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{make_box_brep, make_cone_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let block = make_box_brep(p(-10.0, -10.0, -4.0), 20.0, 20.0, 4.0)?;
    let axis = p(1.0, 0.3, 3.0).normalized()?;
    let cone = make_cone_brep(p(0.0, 0.0, 0.0), axis, 0.0, 3.0, 3.0)?;
    Ok(union(&block, &cone)?)
}
