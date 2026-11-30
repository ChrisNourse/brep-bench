//! The block from the origin to (40, 30, 15) less the pocket from (8, 8, 5) to (32, 22, 15), its
//! corners rounded to 4, its walls drafted 5° about z = 5 so that it widens toward its opening.
use crate::sketch::{block, drafted_through, pulled_up, rounded_rectangle};
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::prism;
use cad_kernel::topo::Brep;
use std::f64::consts::FRAC_1_SQRT_2;

pub fn build() -> Result<Brep, String> {
    // the pocket runs out past the top
    let pocket = prism(&rounded_rectangle([8., 8.], [32., 22.], 4., 5.), 0., 11.)?;
    let solid = combined(&block([0., 0., 0.], [40., 30., 15.])?, &pocket, Op::Cut, 0.)?;
    // its four walls, then its four rounded corners, each through the point 45° round it
    let d = 4. * (1. - FRAC_1_SQRT_2);
    // the walls lean back from the pocket's middle as they rise, the corners' radii growing
    drafted_through(&solid, &[[20., 8., 10.], [32., 15., 10.], [20., 22., 10.], [8., 15., 10.],
        [32. - d, 8. + d, 10.], [32. - d, 22. - d, 10.], [8. + d, 22. - d, 10.], [8. + d, 8. + d, 10.]], &pulled_up(5., 5.))
}
