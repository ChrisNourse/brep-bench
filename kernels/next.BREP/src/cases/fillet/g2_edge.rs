//! The box from the origin to (20, 10, 10) with the edge where its top meets its end x = 20
//! blended curvature-continuously by the kernel's quartic order-2 blend (`fillet_edges_g2_quartic`):
//! in every plane y = c its section is the quartic Bézier on (17, c, 10), (18.5, c, 10),
//! (20, c, 10), (20, c, 8.5) and (20, c, 7), the contacts 3 from the edge. The edge is selected by
//! its middle, (20, 5, 10).
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{fillet_edges_g2_quartic, make_box_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let block = make_box_brep(p(0.0, 0.0, 0.0), 20.0, 10.0, 10.0)?;
    Ok(fillet_edges_g2_quartic(&block, &[p(20.0, 5.0, 10.0)], None, 3.0, None)?)
}
