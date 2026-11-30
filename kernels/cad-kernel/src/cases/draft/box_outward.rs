//! The box from the origin to (20, 12, 10), its four sides drafted 5° outward about z = 0.
use crate::sketch::{block, drafted_through, pulled_up};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let solid = block([0., 0., 0.], [20., 12., 10.])?;
    // a negative draft leans each side out of the material as it rises: the top runs on to meet them
    drafted_through(&solid, &[[10., 0., 5.], [20., 6., 5.], [10., 12., 5.], [0., 6., 5.]], &pulled_up(0., -5.))
}
