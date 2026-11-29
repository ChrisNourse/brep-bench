//! The block (0, 0, 0)–(10, 6, 4) united with a copy of it whose faces each stand 10⁻⁸ to 10⁻⁵ off
//! its own: (−10⁻⁷, 2·10⁻⁷, −10⁻⁵)–(10 + 10⁻⁶, 6 − 10⁻⁸, 4 + 5·10⁻⁸).
use crate::sketch::block;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let first = block([0., 0., 0.], [10., 6., 4.])?;
    let second = block([-1e-7, 2e-7, -1e-5], [10. + 1e-6, 6. - 1e-8, 4. + 5e-8])?;
    Ok(combined(&first, &second, Op::Union, 0.)?)
}
