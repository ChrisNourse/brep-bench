//! A plate from the origin to (14, 8, 4), drilled straight down through along z by two holes of
//! radius 1.25 centered at (3.5, 4) and (10.5, 4), each its own cut by a cylinder reaching 1 past
//! the plate at both faces; then cross-drilled along its length by a bore of radius 1.4 on the
//! line y = 4.5, z = 2, cut by a cylinder reaching 1 past both ends.
use crate::solids::boolean::cut;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{make_box_brep, make_cylinder_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let mut plate = make_box_brep(p(0.0, 0.0, 0.0), 14.0, 8.0, 4.0)?;
    for x in [3.5, 10.5] {
        plate = cut(&plate, &make_cylinder_brep(p(x, 4.0, -1.0), p(0.0, 0.0, 1.0), 1.25, 6.0)?)?;
    }
    let bore = make_cylinder_brep(p(-1.0, 4.5, 2.0), p(1.0, 0.0, 0.0), 1.4, 16.0)?;
    Ok(cut(&plate, &bore)?)
}
