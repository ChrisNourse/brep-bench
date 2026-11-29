//! A plate (0, 0, 0)–(14, 8, 4) drilled down by two holes of radius 1.25 at (3.5, 4) and (10.5, 4),
//! then cross-drilled along x by a bore of radius 1.4 on y = 4.5, z = 2, through both holes.
use crate::sketch::block;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::topo::Brep;

const LENGTH: f64 = 14.;
const WIDTH: f64 = 8.;
const THICKNESS: f64 = 4.;

pub fn build() -> Result<Brep, String> {
    let mut plate = block([0., 0., 0.], [LENGTH, WIDTH, THICKNESS])?;
    for x in [3.5, 10.5] {
        // each drill runs past both faces of the plate
        let drill = prism(&disc([x, 4., -1.], [0., 0., 1.], 1.25), 0., THICKNESS + 2.)?;
        plate = combined(&plate, &drill, Op::Cut, 0.)?;
    }
    // the bore, from x = −1 to 15, past both ends
    let bore = prism(&disc([-1., 4.5, 2.], [1., 0., 0.], 1.4), 0., LENGTH + 2.)?;
    Ok(combined(&plate, &bore, Op::Cut, 0.)?)
}
