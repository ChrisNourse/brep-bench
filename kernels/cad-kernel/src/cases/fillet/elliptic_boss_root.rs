//! A plate from (−20, −15, 0) to (20, 15, 4) joined to an elliptic boss on its top, the elliptic
//! cylinder on x²/10² + y²/6² = 1 (semi-axes 10 along x and 6 along y) from z = 4 to z = 10, the
//! boss's root, where its side meets the plate's top, rounded to radius 2: the pipe a ball of
//! radius 2 sweeps rolling round the boss in the corner, filled in. The boss's top rim stays sharp.
//!
//! The boss is a prism on the ellipse itself (`sketch::elliptic_prism`), its side closed round it,
//! and `fillet::roll` rolls the ball whole round the root.
use super::elliptic_cylinder_rim::FLOOR;
use crate::sketch::{block, elliptic_prism, rolled_within};
use cad_kernel::boolean::{combined, Op};
use cad_kernel::topo::Brep;

const HALF_LENGTH: f64 = 20.;
const HALF_WIDTH: f64 = 15.;
const THICKNESS: f64 = 4.;
const A: f64 = 10.;
const B: f64 = 6.;
const BOSS_HEIGHT: f64 = 6.;
const ROUND: f64 = 2.;

pub fn build() -> Result<Brep, String> {
    let plate = block([-HALF_LENGTH, -HALF_WIDTH, 0.], [HALF_LENGTH, HALF_WIDTH, THICKNESS])?;
    let boss = elliptic_prism(A, B, THICKNESS, THICKNESS + BOSS_HEIGHT)?;
    let part = combined(&plate, &boss, Op::Union, 0.)?;
    // the root picked by its point on the minor axis
    rolled_within(&part, &[[0., B, THICKNESS]], ROUND, FLOOR)
}
