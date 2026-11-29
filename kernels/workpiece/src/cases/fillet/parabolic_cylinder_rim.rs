//! A cylinder of radius 5 on the z axis, from z = 0 to z = 10. Blend the circle where its side
//! meets its top with a conic blend of rho 0.5, a parabola, tangent to the top and to the side each
//! 2 from the edge.
use crate::blends::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let post = rod(s, 2, [0.0, 0.0], 0.0, 10.0, 5.0, 0.0)?;
    let rim = pick(&post, |_, m, _| near(m.z, 10.0) && near(rho(m), 5.0));
    blended(&post, &rim, &conic(2.0, 0.5), true)
}
