//! The cylinder of radius 7.5 on the z axis from z = −15 to 15, united with the cylinder of radius
//! 7.5 whose axis runs 30 from (−10, −8, 5) along (6, 3, −1).
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::topo::Brep;
use cad_kernel::util::space::unit;

const RADIUS: f64 = 7.5;
const LENGTH: f64 = 30.;

pub fn build() -> Result<Brep, String> {
    let upright = prism(&disc([0., 0., -15.], [0., 0., 1.], RADIUS), 0., LENGTH)?;
    let askew = prism(&disc([-10., -8., 5.], unit([6., 3., -1.]), RADIUS), 0., LENGTH)?;
    Ok(combined(&upright, &askew, Op::Union, 0.)?)
}
