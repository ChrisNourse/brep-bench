//! The rib from the origin to (4, 8, 5), the two upright edges of its end face y = 8 rounded to
//! radius 1.99999995 in one fillet, each selected by its middle.
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{fillet_edges, make_box_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let rib = make_box_brep(p(0.0, 0.0, 0.0), 4.0, 8.0, 5.0)?;
    Ok(fillet_edges(&rib, &[p(0.0, 8.0, 2.5), p(4.0, 8.0, 2.5)], None, 1.99999995, false, None)?)
}
