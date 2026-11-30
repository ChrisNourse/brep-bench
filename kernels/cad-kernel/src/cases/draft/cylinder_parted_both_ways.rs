//! The cylinder of radius 10 on z from z = 0 to 20, its side parted at z = 10 and each half
//! drafted 3° inward away from it.
use crate::sketch::faces_through;
use cad_kernel::build::{disc, prism};
use cad_kernel::draft::{drafted, Draft};
use cad_kernel::geom::tolerance;
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let solid = prism(&disc([0., 0., 0.], [0., 0., 1.], 10.), 0., 20.)?;
    let side = faces_through(&solid, &[[10., 0., 5.]])?;
    // parted: the half above the neutral plane pulled up, the half below pulled down, each a cone
    // through the parting circle, creased there
    let draft = Draft { pull: [0., 0., 1.], neutral: [0., 0., 10.], angle: 3f64.to_radians(), parted: true };
    Ok(drafted(&solid, &side, &draft, tolerance(solid.size()))?)
}
