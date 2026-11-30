//! The box from the origin to (30, 10, 10), its four sides drafted 30° inward about z = 0, which
//! consumes its top: a hip roof, its ridge at 5√3.
use crate::sketch::{block, drafted_through, pulled_up};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let solid = block([0., 0., 0.], [30., 10., 10.])?;
    // the two long sides close over the top and meet in the ridge, the short ones cut its ends:
    // nothing of the top is left
    drafted_through(&solid, &[[15., 0., 5.], [30., 5., 5.], [15., 10., 5.], [0., 5., 5.]], &pulled_up(0., 30.))
}
