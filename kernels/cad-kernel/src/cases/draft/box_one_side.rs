//! The box from the origin to (20, 12, 10), its side x = 20 drafted 10° inward about z = 0.
use crate::sketch::{block, drafted_through, pulled_up};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let solid = block([0., 0., 0.], [20., 12., 10.])?;
    drafted_through(&solid, &[[20., 6., 5.]], &pulled_up(0., 10.))
}
