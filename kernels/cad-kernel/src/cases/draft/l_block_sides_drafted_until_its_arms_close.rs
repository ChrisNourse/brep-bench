//! The L through (0, 0), (20, 0), (20, 5), (5, 5), (5, 15) and (0, 15), 8 high, its six sides
//! drafted 30° inward about z = 0: drafted that steeply, the sides of each 5-wide arm meet in a
//! ridge at 2.5 / tan 30° ≈ 4.33, under the top, and nothing of the top is left.
use crate::sketch::{faces_through, l_block};
use cad_kernel::draft::{drafted, Draft};
use cad_kernel::geom::tolerance;
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let solid = l_block()?;
    let sides = faces_through(&solid, &[[10., 0., 4.], [20., 2.5, 4.], [12., 5., 4.], [5., 10., 4.], [2.5, 15., 4.], [0., 7., 4.]])?;
    // each arm's sides close in its own ridge, and the top goes with them
    let draft = Draft { pull: [0., 0., 1.], neutral: [0., 0., 0.], angle: 30f64.to_radians(), parted: false };
    Ok(drafted(&solid, &sides, &draft, tolerance(solid.size()))?)
}
