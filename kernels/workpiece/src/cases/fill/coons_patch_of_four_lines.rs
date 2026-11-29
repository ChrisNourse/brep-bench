//! Four straight edges that close a skew quadrilateral, from (0, 0, 5) to (10, 0, 5), to (10, 10,
//! 15), to (0, 10, 5) and back to (0, 0, 5). Fill them with a surface: the bilinearly blended Coons
//! patch of the four edges. With u and v running from 0 to 1 along the edges on y = 0 and on x = 0,
//! it is the sum of the blends between opposite edges less the blend of the four corners, every
//! blend linear, its blending functions 1 − t and t. With straight edges it is the hyperbolic
//! paraboloid z = 5 + xy/10 over the square from (0, 0) to (10, 10), which is also the ruled
//! surface between the edges on y = 0 and y = 10, so it may be built as either. A fill by any other
//! rule makes a different surface: one that minimizes some energy, or a Coons patch blended by
//! cubic Hermite functions, 1 − 3t² + 2t³ and 3t² − 2t³, as some kernels' Coons fills are, which
//! here has the same volume under it but not the same area.
use crate::misc::*;
use crate::prelude::*;
use std::sync::Arc;
use workpiece_core::world::topo::Curve3;

pub fn build(_: &mut Scene) -> Built {
    let corners = [
        Point3::new(0.0, 0.0, 5.0),
        Point3::new(10.0, 0.0, 5.0),
        Point3::new(10.0, 10.0, 15.0),
        Point3::new(0.0, 10.0, 5.0),
    ];
    let mut sides = Vec::new();
    for k in 0..4 {
        let edge = given(Curve3::line(corners[k], corners[(k + 1) % 4]))?;
        sides.push((Arc::new(edge), (0.0, 1.0)));
    }
    let sides: [_; 4] = sides
        .try_into()
        .map_err(|_| Grade::Crashed("setup: four edges".into()))?;
    // The Coons patch of the four, and everything under it.
    let patch = done(workpiece_shape::between(&sides, "patch"))?;
    block_under(&patch.faces[0].surface)
}
