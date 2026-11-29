//! The cylinder of radius 3.5 along x, from x = −7 to 7, and the cylinder of radius 3.5 along y,
//! from y = −7 to 7, its axis at z = 0.0002: their common part, the Steinmetz solid lifted a hair.
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::topo::Brep;

const RADIUS: f64 = 3.5;
const HALF: f64 = 7.;
const LIFT: f64 = 2e-4;

pub fn build() -> Result<Brep, String> {
    let along_x = prism(&disc([-HALF, 0., 0.], [1., 0., 0.], RADIUS), 0., 2. * HALF)?;
    let along_y = prism(&disc([0., -HALF, LIFT], [0., 1., 0.], RADIUS), 0., 2. * HALF)?;
    Ok(combined(&along_x, &along_y, Op::Common, 0.)?)
}
