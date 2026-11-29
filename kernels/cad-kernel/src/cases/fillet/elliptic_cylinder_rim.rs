//! An elliptic cylinder from z = 0 to z = 8 on the ellipse x²/10² + y²/6² = 1 (semi-axes 10 along
//! x and 6 along y), the ellipse where its side meets its top rounded to radius 2: the pipe a ball
//! of radius 2 sweeps rolling round the inside of the rim, touching the top and the side.
//!
//! The prism is on the ellipse itself (`sketch::elliptic_prism`), its side closed round it, and
//! `fillet::roll` rolls the ball whole round the rim: its centre where the top's plane moved down 2
//! meets the side's offset 2 in.
use crate::sketch::{elliptic_prism, rolled_within};
use cad_kernel::topo::Brep;

const A: f64 = 10.;
const B: f64 = 6.;
const HEIGHT: f64 = 8.;
const ROUND: f64 = 2.;
/// The tolerance (mm) each round is fitted and its Boolean made to at least, here and in
/// `elliptic_hole_rim` and `elliptic_boss_root`: at the part's own the Boolean's search for where
/// the canal, tangent to the side, meets it is refused ("an edge met with a face").
pub const FLOOR: f64 = 1e-5;

pub fn build() -> Result<Brep, String> {
    // the rim picked by its point on the minor axis
    rolled_within(&elliptic_prism(A, B, 0., HEIGHT)?, &[[0., B, HEIGHT]], ROUND, FLOOR)
}
