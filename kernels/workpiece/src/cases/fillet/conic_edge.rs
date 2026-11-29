//! A block, the box from the origin to (20, 10, 10). Blend the edge where its top, z = 10, meets
//! its end, x = 20, with a conic blend of rho 0.5, a parabola, tangent to the top and to the end
//! each 3 from the edge.
use crate::blends::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let solid = block(s, [0.0; 3], [20.0, 10.0, 10.0])?;
    let edge = pick(&solid, |_, m, _| near(m.z, 10.0) && near(m.x, 20.0));
    blended(&solid, &edge, &conic(3.0, 0.5), true)
}
