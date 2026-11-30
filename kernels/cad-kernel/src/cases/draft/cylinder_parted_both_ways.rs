//! The cylinder of radius 10 on z from z = 0 to 20, its side parted at z = 10 and each half
//! drafted 3° inward away from it.
use crate::sketch::{drafted_through, pulled_up};
use cad_kernel::build::{disc, prism};
use cad_kernel::draft::Draft;
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let solid = prism(&disc([0., 0., 0.], [0., 0., 1.], 10.), 0., 20.)?;
    // parted: the half above the neutral plane pulled up, the half below pulled down, each a cone
    // through the parting circle, creased there
    drafted_through(&solid, &[[10., 0., 5.]], &Draft { parted: true, ..pulled_up(10., 3.) })
}
