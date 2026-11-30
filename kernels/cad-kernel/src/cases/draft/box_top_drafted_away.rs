//! The box from the origin to (30, 10, 10), its four sides drafted 30° inward about z = 0, which
//! consumes its top: a hip roof, its ridge at 5√3.
use crate::sketch::{block, faces_through};
use cad_kernel::draft::{drafted, Draft};
use cad_kernel::geom::tolerance;
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let solid = block([0., 0., 0.], [30., 10., 10.])?;
    let sides = faces_through(&solid, &[[15., 0., 5.], [30., 5., 5.], [15., 10., 5.], [0., 5., 5.]])?;
    // the two long sides close over the top and meet in the ridge, the short ones cut its ends:
    // nothing of the top is left
    let draft = Draft { pull: [0., 0., 1.], neutral: [0., 0., 0.], angle: 30f64.to_radians(), parted: false };
    Ok(drafted(&solid, &sides, &draft, tolerance(solid.size()))?)
}
