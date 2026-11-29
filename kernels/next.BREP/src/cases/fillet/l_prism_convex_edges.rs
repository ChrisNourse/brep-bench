//! The prism 5 high on the L-shaped hexagon (0, 0), (9, 0), (9, 3), (3, 3), (3, 7), (0, 7), every
//! edge but its one concave upright edge (at (3, 3)) rounded to radius 1 in one fillet: the five
//! convex upright edges and the six edges of the top and of the bottom, each selected by its middle.
use crate::solids::{p, polygon};
use crate::Refusal;
use brep_kernel::{extrude_profile_brep, fillet_edges, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let corners = [(0.0, 0.0), (9.0, 0.0), (9.0, 3.0), (3.0, 3.0), (3.0, 7.0), (0.0, 7.0)];
    let outline = polygon(&corners.map(|(x, y)| p(x, y, 0.0)))?;
    let prism = extrude_profile_brep(&outline, p(0.0, 0.0, 1.0), 5.0)?;
    let mut middles = Vec::new();
    for (i, &(x, y)) in corners.iter().enumerate() {
        let (u, v) = corners[(i + 1) % corners.len()];
        let (mx, my) = ((x + u) / 2.0, (y + v) / 2.0);
        middles.extend([p(mx, my, 0.0), p(mx, my, 5.0)]);
        if (x, y) != (3.0, 3.0) {
            middles.push(p(x, y, 2.5));
        }
    }
    Ok(fillet_edges(&prism, &middles, None, 1.0, false, None)?)
}
