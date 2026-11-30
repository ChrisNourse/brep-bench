//! A plate from (−15, −10, 0) to (15, 10, 4) with a hole right through it on the ellipse
//! x²/6² + y²/3² = 1 (semi-axes 6 along x and 3 along y), the hole's rim on the top face rounded
//! to radius 1: the pipe a ball of radius 1 sweeps rolling round the rim touching the top and the
//! hole's wall. The rim on the bottom face stays sharp.
//!
//! The hole is cut by a prism on the ellipse itself (`sketch::elliptic_prism`), its wall closed
//! round it, and `fillet::roll` rolls the ball whole round the rim.
use super::elliptic_cylinder_rim::FLOOR;
use crate::sketch::{block, elliptic_prism, rolled_within};
use cad_kernel::boolean::{combined, Op};
use cad_kernel::topo::Brep;

const HALF_LENGTH: f64 = 15.;
const HALF_WIDTH: f64 = 10.;
const THICKNESS: f64 = 4.;
const A: f64 = 6.;
const B: f64 = 3.;
const ROUND: f64 = 1.;

pub fn build() -> Result<Brep, String> {
    let plate = block([-HALF_LENGTH, -HALF_WIDTH, 0.], [HALF_LENGTH, HALF_WIDTH, THICKNESS])?;
    // the drill runs past both faces, from z = −1 to z = 5
    let drill = elliptic_prism(A, B, -1., THICKNESS + 1.)?;
    let drilled = combined(&plate, &drill, Op::Cut, 0.)?;
    // the top rim picked by its point on the minor axis
    rolled_within(&drilled, &[[0., B, THICKNESS]], ROUND, FLOOR)
}
