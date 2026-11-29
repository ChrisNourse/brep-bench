//! The cone on the z axis from the disk of radius 6.5 at z = 0 to its apex at (0, 0, 3.5), its foot
//! rim rounded to radius 0.15; the round then deleted, the base running on outward and the side
//! down until they meet again in the circle of radius 6.5 at z = 0.
//!
//! The rounded cone is a `build::cone`, its foot rim rolled by `fillet::roll` and the round's piece
//! cut away (`sketch::rolled`); the round, the face on a torus, is deleted (`defeature::deleted`).
use crate::sketch::{deleted_where, rolled};
use cad_kernel::build::cone;
use cad_kernel::geom::{Surface, V};
use cad_kernel::topo::Brep;

const UP: V = [0., 0., 1.];

pub fn build() -> Result<Brep, String> {
    let solid = cone([0., 0., 0.], UP, 6.5, 0., 3.5)?;
    let rounded = rolled(&solid, &[[6.5, 0., 0.]], 0.15)?;
    deleted_where(&rounded, |s| matches!(s, Surface::Torus(..)))
}
