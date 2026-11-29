//! An elliptic cylinder from z = 0 to z = 8 on the ellipse x²/10² + y²/6² = 1 (semi-axes 10 along
//! x and 6 along y), the ellipse where its side meets its top rounded to radius 2: the pipe a ball
//! of radius 2 sweeps rolling round the inside of the rim, touching the top and the side.
//!
//! The floor's one edge is the ellipse itself (`ProfileEdge::Exact` of `Curve::Ellipse`), so the
//! side `prism` sweeps from it is closed round it, and `fillet::roll` rolls the ball whole round
//! the rim: its centre where the top's plane moved down 2 meets the side's offset 2 in.
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{prism, Profile, ProfileEdge};
use cad_kernel::fillet::roll;
use cad_kernel::geom::{tolerance_over, Curve, Frame};
use cad_kernel::topo::Brep;

const A: f64 = 10.;
const B: f64 = 6.;
const HEIGHT: f64 = 8.;
const ROUND: f64 = 2.;

/// The tolerance (mm) the Booleans with a rolled round are made to at least: the canal is tangent
/// to both faces it rolls on, and its fit is read to no better.
pub const FLOOR: f64 = 1e-5;

/// The cylinder on the ellipse of semi-axes `a` along x and `b` along y about the z axis, from
/// z = `z[0]` to `z[1]`, its side named `side`.
pub fn cylinder(a: f64, b: f64, z: [f64; 2]) -> Result<Brep, String> {
    let f = Frame { o: [0., 0., z[0]], ..Frame::WORLD };
    let floor = Profile { origin: f.o, normal: f.z,
                          loops: vec![vec![ProfileEdge::Exact(Curve::Ellipse(f, a, b))]],
                          names: vec![vec!["side".into()]] };
    prism(&floor, 0., z[1] - z[0])
}

/// `part` with its edge through `at` rounded to `r`: the round taken off a convex edge and filled
/// in at a concave one, made to the tolerance `FLOOR` at least.
pub fn rounded(part: &Brep, at: [f64; 3], r: f64) -> Result<Brep, String> {
    let round = roll(part, at, r, tolerance_over(part.size(), FLOOR))?;
    let op = if round.concave { Op::Union } else { Op::Cut };
    Ok(combined(part, &round.piece, op, FLOOR)?)
}

pub fn build() -> Result<Brep, String> {
    // the rim picked by its point on the minor axis
    rounded(&cylinder(A, B, [0., HEIGHT])?, [0., B, HEIGHT], ROUND)
}
