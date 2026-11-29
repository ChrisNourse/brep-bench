//! The cylinder of radius 2 along x, from x = −13 to 13, united with the cylinder of radius 5.5
//! along y, from y = −13 to 13, its axis at z = 7.499995: they overlap by 5·10⁻⁶ about (0, 0, 2).
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::topo::Brep;

const HALF: f64 = 13.;

pub fn build() -> Result<Brep, String> {
    let along_x = prism(&disc([-HALF, 0., 0.], [1., 0., 0.], 2.), 0., 2. * HALF)?;
    let along_y = prism(&disc([0., -HALF, 7.5 - 5e-6], [0., 1., 0.], 5.5), 0., 2. * HALF)?;
    Ok(combined(&along_x, &along_y, Op::Union, 0.)?)
}
