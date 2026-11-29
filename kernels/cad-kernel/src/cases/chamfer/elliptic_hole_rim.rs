//! The plate from (−15, −10, 0) to (15, 10, 4) with a hole right through it on the ellipse
//! x²/6² + y²/3² = 1 (semi-axes 6 along x and 3 along y), the hole's rim on the top face chamfered
//! by 1 on both faces: 1 out from the rim across the top, square to it, and 1 down the wall. The
//! chamfer is a countersink of constant slope 45° between the ellipse at z = 3 on the wall and the
//! ellipse's outer parallel curve at distance 1 on the top; the rim on the bottom stays sharp.
//!
//! The drill's floor is the ellipse itself (`ProfileEdge::Exact` of `Curve::Ellipse`), so its wall
//! is closed round it. `fillet::flat_along` reads the leg on the top where the top meets the wall
//! offset 1 out (the outer parallel curve), and the leg down the wall where the wall meets the
//! top's plane moved down 1, and fits the flat between them.
use crate::sketch::block;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{prism, Profile, ProfileEdge};
use cad_kernel::fillet::flat_along;
use cad_kernel::geom::{tolerance, Curve, Frame};
use cad_kernel::topo::Brep;

const A: f64 = 6.;
const B: f64 = 3.;
const THICKNESS: f64 = 4.;
const DISTANCE: f64 = 1.;

pub fn build() -> Result<Brep, String> {
    let plate = block([-15., -10., 0.], [15., 10., THICKNESS])?;
    // the drill on the ellipse at z = −1, running past both faces to z = 5
    let below = Frame { o: [0., 0., -1.], ..Frame::WORLD };
    let section = Profile { origin: below.o, normal: below.z,
                            loops: vec![vec![ProfileEdge::Exact(Curve::Ellipse(below, A, B))]],
                            names: vec![vec!["wall".into()]] };
    let drill = prism(&section, 0., THICKNESS + 2.)?;
    let drilled = combined(&plate, &drill, Op::Cut, 0.)?;
    // the top rim picked by a point on it: the flat between the leg 1 out across the top and the
    // leg 1 down the wall
    let piece = flat_along(&drilled, [0., B, THICKNESS], [DISTANCE, DISTANCE], None,
                           tolerance(drilled.size()))?;
    // the rim is convex (the plate's material lies in the wedge between the top and the wall): its
    // piece is taken away
    Ok(combined(&drilled, &piece, Op::Cut, 0.)?)
}
