//! The L through (0, 0), (20, 0), (20, 5), (5, 5), (5, 15) and (0, 15), 8 high, its six sides
//! drafted 30° inward about z = 0: drafted that steeply, the sides of each 5-wide arm meet in a
//! ridge at 2.5 / tan 30° ≈ 4.33, under the top, and nothing of the top is left.
use crate::sketch::{drafted_through, l_block, pulled_up};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let solid = l_block()?;
    // each arm's sides close in its own ridge, and the top goes with them
    drafted_through(&solid, &[[10., 0., 4.], [20., 2.5, 4.], [12., 5., 4.], [5., 10., 4.], [2.5, 15., 4.], [0., 7., 4.]], &pulled_up(0., 30.))
}
