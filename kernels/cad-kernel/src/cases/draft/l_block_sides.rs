//! The L through (0, 0), (30, 0), (30, 10), (10, 10), (10, 25) and (0, 25), 12 high, its six
//! sides drafted 6° inward about z = 0.
use crate::sketch::{faces_through, polygon};
use cad_kernel::build::prism;
use cad_kernel::draft::{drafted, Draft};
use cad_kernel::geom::tolerance;
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let solid = prism(&polygon(&[[0., 0., 0.], [30., 0., 0.], [30., 10., 0.], [10., 10., 0.], [10., 25., 0.], [0., 25., 0.]]), 0., 12.)?;
    let sides = faces_through(&solid, &[[15., 0., 6.], [30., 5., 6.], [20., 10., 6.], [10., 17., 6.], [5., 25., 6.], [0., 12., 6.]])?;
    // the two sides at the concave corner, each run on past it, meet where their planes cross
    let draft = Draft { pull: [0., 0., 1.], neutral: [0., 0., 0.], angle: 6f64.to_radians(), parted: false };
    Ok(drafted(&solid, &sides, &draft, tolerance(solid.size()))?)
}
