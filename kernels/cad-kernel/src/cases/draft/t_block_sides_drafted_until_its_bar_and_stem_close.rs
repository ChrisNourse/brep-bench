//! The T through (0, 0), (20, 0), (20, 4), (13, 4), (13, 16), (7, 16), (7, 4) and (0, 4), 8 high,
//! its eight sides drafted 45° inward about z = 0: the bar's long sides meet in a ridge at height
//! 2 and the stem's at 3, both under the top, and nothing of the top is left.
use crate::sketch::{drafted_through, polygon, pulled_up};
use cad_kernel::build::prism;
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let t = polygon(&[[0., 0., 0.], [20., 0., 0.], [20., 4., 0.], [13., 4., 0.], [13., 16., 0.], [7., 16., 0.], [7., 4., 0.], [0., 4., 0.]]);
    let solid = prism(&t, 0., 8.)?;
    // the bar's sides and the stem's each close in a ridge, and the top goes with them
    drafted_through(&solid, &[[10., 0., 1.], [20., 2., 1.], [16., 4., 1.], [13., 10., 1.], [10., 16., 1.], [7., 10., 1.],
        [3., 4., 1.], [0., 2., 1.]], &pulled_up(0., 45.))
}
