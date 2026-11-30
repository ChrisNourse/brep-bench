//! The block from the origin to (10, 6, 4) united with its copy whose faces each stand a hair off,
//! the block from (−10⁻⁷, 2·10⁻⁷, −10⁻⁵) to (10 + 10⁻⁶, 6 − 10⁻⁸, 4 + 5·10⁻⁸).
use crate::solids::boolean::union;
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{make_box_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let first = make_box_brep(p(0.0, 0.0, 0.0), 10.0, 6.0, 4.0)?;
    let (lo, hi) = ([-1e-7, 2e-7, -1e-5], [10.0 + 1e-6, 6.0 - 1e-8, 4.0 + 5e-8]);
    let second = make_box_brep(p(lo[0], lo[1], lo[2]), hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2])?;
    Ok(union(&first, &second)?)
}
