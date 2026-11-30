//! The plate from (−20, −20, 0) to (20, 20, 5) with a boss of radius 8 on z from z = 5 to 17, its
//! side drafted 4° inward about z = 5.
use crate::sketch::{block, drafted_through, pulled_up};
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let plate = block([-20., -20., 0.], [20., 20., 5.])?;
    let boss = prism(&disc([0., 0., 5.], [0., 0., 1.], 8.), 0., 12.)?;
    let solid = combined(&plate, &boss, Op::Union, 0.)?;
    // the boss's cylinder becomes the cone through its foot, its top shrinking to meet it
    drafted_through(&solid, &[[8., 0., 11.]], &pulled_up(5., 4.))
}
