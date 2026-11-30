//! The block −12 ≤ x ≤ 12, −8 ≤ y ≤ 8, 0 ≤ z ≤ 8 with the elliptic hole x²/36 + y²/9 < 1 bored
//! through it along z.
use crate::sketch::block;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{prism, Profile, ProfileEdge};
use cad_kernel::geom::{Curve, Frame};
use cad_kernel::topo::Brep;

const DEPTH: f64 = 8.;

pub fn build() -> Result<Brep, String> {
    let plate = block([-12., -8., 0.], [12., 8., DEPTH])?;
    // the drill on the ellipse, running past both faces from z = −1 to z = 9
    let rim = ProfileEdge::Exact(Curve::Ellipse(Frame::WORLD, 6., 3.));
    let section = Profile { origin: [0., 0., 0.], normal: [0., 0., 1.], loops: vec![vec![rim]],
                            names: Vec::new() };
    let drill = prism(&section, -1., DEPTH + 1.)?;
    Ok(combined(&plate, &drill, Op::Cut, 0.)?)
}
