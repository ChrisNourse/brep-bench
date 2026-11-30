//! The block from the origin to (40, 30, 15) less the pocket from (8, 8, 5) to (32, 22, 15), its
//! walls drafted 5° about z = 5 so that it widens toward its opening.
use crate::sketch::{block, drafted_through, pulled_up};
use cad_kernel::boolean::{combined, Op};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    // the pocket runs out past the top
    let solid = combined(&block([0., 0., 0.], [40., 30., 15.])?, &block([8., 8., 5.], [32., 22., 16.])?, Op::Cut, 0.)?;
    // each wall faces the pocket's middle, so leaning it into the material as it rises widens the
    // pocket, the opening in the top growing to meet the walls
    drafted_through(&solid, &[[8., 15., 10.], [32., 15., 10.], [20., 8., 10.], [20., 22., 10.]], &pulled_up(5., 5.))
}
