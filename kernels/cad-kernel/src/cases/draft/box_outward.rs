//! The box from the origin to (20, 12, 10), its four sides drafted 5° outward about z = 0.
use crate::sketch::{block, faces_through};
use cad_kernel::draft::{drafted, Draft};
use cad_kernel::geom::tolerance;
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let solid = block([0., 0., 0.], [20., 12., 10.])?;
    let sides = faces_through(&solid, &[[10., 0., 5.], [20., 6., 5.], [10., 12., 5.], [0., 6., 5.]])?;
    // a negative draft leans each side out of the material as it rises: the top runs on to meet them
    let draft = Draft { pull: [0., 0., 1.], neutral: [0., 0., 0.], angle: -5f64.to_radians(), parted: false };
    Ok(drafted(&solid, &sides, &draft, tolerance(solid.size()))?)
}
