//! An L-shaped block. Its section in the xz plane is the polygon through (0, 0, 0), (10, 0, 0),
//! (10, 0, 3), (3, 0, 3), (3, 0, 10) and (0, 0, 10); extrude it along +y from y = 0 to y = 10. The
//! block has one concave edge: the inside corner, the line x = 3, z = 3 along y, where the face z =
//! 3 (from x = 3 to x = 10) meets the face x = 3 (from z = 3 to z = 10).
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let foot = block(s, [0.0, 0.0, 0.0], [10.0, 10.0, 3.0])?;
    let leg = block(s, [0.0, 0.0, 3.0], [3.0, 10.0, 10.0])?;
    let l = apply(Op::Union, &foot, &leg)?;
    let inside = pick(&l, |_, m, _| near(m.x, 3.0) && near(m.z, 3.0));
    let shape = flat(7.0, 7.0);
    blended(&l, &inside, &shape, true)
}
