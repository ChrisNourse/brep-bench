//! The box from the origin to (20, 12, 10), its side x = 20 drafted 10° inward about z = 0.
use crate::sketch::{block, faces_through};
use cad_kernel::draft::{drafted, Draft};
use cad_kernel::geom::tolerance;
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let solid = block([0., 0., 0.], [20., 12., 10.])?;
    let side = faces_through(&solid, &[[20., 6., 5.]])?;
    let draft = Draft { pull: [0., 0., 1.], neutral: [0., 0., 0.], angle: 10f64.to_radians(), parted: false };
    Ok(drafted(&solid, &side, &draft, tolerance(solid.size()))?)
}
