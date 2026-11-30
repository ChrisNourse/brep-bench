//! The L through (0, 0), (30, 0), (30, 10), (10, 10), (10, 25) and (0, 25), 12 high, its six
//! sides drafted 6° inward about z = 0.
use crate::sketch::{drafted_through, polygon, pulled_up};
use cad_kernel::build::prism;
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let solid = prism(&polygon(&[[0., 0., 0.], [30., 0., 0.], [30., 10., 0.], [10., 10., 0.], [10., 25., 0.], [0., 25., 0.]]), 0., 12.)?;
    // the two sides at the concave corner, each run on past it, meet where their planes cross
    drafted_through(&solid, &[[15., 0., 6.], [30., 5., 6.], [20., 10., 6.], [10., 17., 6.], [5., 25., 6.], [0., 12., 6.]], &pulled_up(0., 6.))
}
