//! Four parabolic arcs that close a loop over the square from (0, 0) to (10, 10), each a quadratic
//! Bézier curve in a vertical plane, given by its three control points:
use crate::misc::*;
use crate::prelude::*;
use std::sync::Arc;
use workpiece_core::world::topo::Curve3;

pub fn build(_: &mut Scene) -> Built {
    let p = Point3::new;
    let arcs = [
        [p(0.0, 0.0, 10.0), p(5.0, 0.0, 14.0), p(10.0, 0.0, 10.0)],
        [p(10.0, 0.0, 10.0), p(10.0, 5.0, 6.0), p(10.0, 10.0, 10.0)],
        [p(10.0, 10.0, 10.0), p(5.0, 10.0, 6.0), p(0.0, 10.0, 10.0)],
        [p(0.0, 10.0, 10.0), p(0.0, 5.0, 14.0), p(0.0, 0.0, 10.0)],
    ];
    let mut sides = Vec::new();
    for hull in arcs {
        let arc = given(Curve3::new(2, bezier_knots(2), hull.to_vec(), None))?;
        sides.push((Arc::new(arc), (0.0, 1.0)));
    }
    let sides: [_; 4] = sides
        .try_into()
        .map_err(|_| Grade::Crashed("setup: four arcs".into()))?;
    // The Coons patch of the four, and everything under it.
    let patch = done(workpiece_shape::between(&sides, "patch"))?;
    block_under(&patch.faces[0].surface)
}
