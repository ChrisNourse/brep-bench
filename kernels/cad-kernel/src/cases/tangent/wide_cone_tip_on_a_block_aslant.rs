//! The block (−10, −10, −4)–(10, 10, 0) united with a cone standing on its apex at the origin, the
//! middle of the block's top: base radius 3 at 3 along its axis (1, 0.3, 3).
use crate::sketch::block;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::cone;
use cad_kernel::topo::Brep;
use cad_kernel::util::space::unit;

const RADIUS: f64 = 3.;
const LENGTH: f64 = 3.;

pub fn build() -> Result<Brep, String> {
    let stock = block([-10., -10., -4.], [10., 10., 0.])?;
    let cone = cone([0., 0., 0.], unit([1., 0.3, 3.]), 0., RADIUS, LENGTH)?;
    Ok(combined(&stock, &cone, Op::Union, 0.)?)
}
