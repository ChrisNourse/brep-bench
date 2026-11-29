//! An elliptic cylinder from z = 0 to z = 8 on the ellipse x²/10² + y²/6² = 1 (semi-axes 10 along x
//! and 6 along y), the ellipse where its side meets its top chamfered by 2 on both faces: 2 in from
//! the rim across the top, square to it, and 2 down the side. The chamfer is the ruled surface of
//! constant slope 45° between the ellipse's inner parallel curve at distance 2 on the top and the
//! ellipse at z = 6 on the side.
//!
//! The floor's one edge is the ellipse itself (`ProfileEdge::Exact` of `Curve::Ellipse`), so the
//! side `prism` sweeps from it is closed round it. `fillet::flat_along` reads the leg on the top
//! where the top meets the side offset 2 in (the swept ellipse's offset, its foot by the ellipse's
//! nearest point: the inner parallel curve), and the leg down the side where the side meets the
//! top's plane moved down 2, and fits the flat between them.
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{prism, Profile, ProfileEdge};
use cad_kernel::fillet::flat_along;
use cad_kernel::geom::{tolerance, Curve, Frame};
use cad_kernel::topo::Brep;

const A: f64 = 10.;
const B: f64 = 6.;
const HEIGHT: f64 = 8.;
const DISTANCE: f64 = 2.;

pub fn build() -> Result<Brep, String> {
    let floor = Profile { origin: [0., 0., 0.], normal: [0., 0., 1.],
                          loops: vec![vec![ProfileEdge::Exact(Curve::Ellipse(Frame::WORLD, A, B))]],
                          names: vec![vec!["side".into()]] };
    let cylinder = prism(&floor, 0., HEIGHT)?;
    // the top rim picked by a point on it: the flat between the leg 2 in across the top and the leg
    // 2 down the side
    let piece = flat_along(&cylinder, [0., B, HEIGHT], [DISTANCE, DISTANCE], None,
                           tolerance(cylinder.size()))?;
    // the rim is convex: its piece is taken away
    Ok(combined(&cylinder, &piece, Op::Cut, 0.)?)
}
