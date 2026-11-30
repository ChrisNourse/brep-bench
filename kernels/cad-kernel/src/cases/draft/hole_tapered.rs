//! The block from (−15, −15, 0) to (15, 15, 20) bored along z by a hole of radius 6, its wall
//! drafted 3° about z = 0 so that it widens as it rises.
use crate::sketch::{block, drafted_through, pulled_up};
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    // the drill runs past the floor and the top
    let drill = prism(&disc([0., 0., -1.], [0., 0., 1.], 6.), 0., 22.)?;
    let solid = combined(&block([-15., -15., 0.], [15., 15., 20.])?, &drill, Op::Cut, 0.)?;
    // a hole's wall faces its axis, so leaning it into the material as it rises widens the hole
    drafted_through(&solid, &[[6., 0., 10.]], &pulled_up(0., 3.))
}
