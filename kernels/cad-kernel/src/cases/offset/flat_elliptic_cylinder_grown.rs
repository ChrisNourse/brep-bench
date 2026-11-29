//! The elliptic cylinder x²/100 + y²/4 ≤ 1 from z = 0 to z = 10, grown by 1: the ellipse curves
//! more tightly at the ends of its long axis (radius 0.4) than the distance grown.
use cad_kernel::build::{prism, Profile, ProfileEdge};
use cad_kernel::geom::{Curve, Frame};
use cad_kernel::offset::{grown, Join};
use cad_kernel::topo::Brep;

const A: f64 = 10.;
const B: f64 = 2.;
const HEIGHT: f64 = 10.;

pub fn build() -> Result<Brep, String> {
    // the floor's one edge the ellipse itself, so the side swept from it is closed round it
    let end = Profile { origin: [0., 0., 0.], normal: [0., 0., 1.],
                        loops: vec![vec![ProfileEdge::Exact(Curve::Ellipse(Frame::WORLD, A, B))]],
                        names: Vec::new() };
    grown(&prism(&end, 0., HEIGHT)?, 1., Join::Round)
}
