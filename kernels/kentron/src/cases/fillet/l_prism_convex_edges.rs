//! A prism 5 high on the L-shaped hexagon (0, 0), (9, 0), (9, 3), (3, 3), (3, 7), (0, 7), every
//! edge but the concave upright one from (3, 3, 0) to (3, 3, 5) rounded to radius 1 in one
//! operation: the five convex upright edges and the six edges of the top and of the bottom.
use crate::bench::{edge_through, edges, p, v};
use crate::shared::fillet::prism;
use crate::Refusal;
use kentron::blend;
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    let corners = [(0.0, 0.0), (9.0, 0.0), (9.0, 3.0), (3.0, 3.0), (3.0, 7.0), (0.0, 7.0)];
    let outline: Vec<_> = corners.iter().map(|&(x, y)| p(x, y, 0.0)).collect();
    let solid = prism(m, &outline, v(0.0, 0.0, 5.0))?;
    let concave = edge_through(m, solid, p(3.0, 3.0, 2.5))?;
    let convex: Vec<Shape> = edges(m, solid).into_iter().filter(|e| e.node != concave.node).collect();
    Ok(blend::fillet(m, solid, &convex, 1.0)?)
}
