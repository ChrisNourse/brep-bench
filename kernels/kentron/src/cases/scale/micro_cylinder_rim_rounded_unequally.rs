//! The cylinder of `fillet/elliptic-section-cylinder-rim` at a hundredth of its size: radius 0.05
//! on the z axis from z = 0 to z = 0.1, the circle where its side meets its top rounded unequally,
//! 0.01 across the top and 0.03 down the side, its section a quarter ellipse.
use crate::bench::{edge_through, face_through, p};
use crate::Refusal;
use kentron::blend::{self, ConicFilletEdge, ConicSection};
use kentron::primitives::Cylinder;
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    let cylinder = Cylinder::new(0.05, 0.1).build(m)?;
    // (A point on the rim away from the side's seam.)
    let rim = edge_through(m, cylinder, p(0.0, 0.05, 0.1))?;
    let top = face_through(m, cylinder, p(0.0, 0.0, 0.1))?;
    let round = ConicFilletEdge { edge: rim, distances: (0.01, 0.03), face: Some(top), section: ConicSection::Elliptic };
    Ok(blend::fillet_conic_edges(m, cylinder, &[round])?)
}
