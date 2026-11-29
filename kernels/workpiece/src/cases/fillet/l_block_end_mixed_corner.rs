//! An L-block, the union of the box from the origin to (20, 10, 6), its foot, and the box from the
//! origin to (6, 10, 20), its upright. Where the foot's top, z = 6, meets the upright's face x = 6,
//! they make a concave edge along y, from (6, 0, 6) to (6, 10, 6). At its end y = 0 the concave
//! edge meets two convex edges of the end face y = 0: the one up the upright, from (6, 0, 6) to (6,
//! 0, 20), and the one along the foot, from (6, 0, 6) to (20, 0, 6). Round all three to radius 2.
//! One concave and two convex rounds meet at the corner (6, 0, 6).
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let foot = block(s, [0.0; 3], [20.0, 10.0, 6.0])?;
    let upright = block(s, [0.0; 3], [6.0, 10.0, 20.0])?;
    let l = apply(Op::Union, &foot, &upright)?;
    // First the inside edge, then the chain it makes of the end face's
    // two edges beside it.
    let inside = pick(&l, |_, m, _| near(m.x, 6.0) && near(m.z, 6.0));
    let rounded = blended(&l, &inside, &round(2.0), true)?;
    let chain = pick(&rounded, |a, m, b| {
        near(a.y, 0.0)
            && near(m.y, 0.0)
            && near(b.y, 0.0)
            && ((near(m.x, 6.0) && m.z > 7.0)
                || (near(m.z, 6.0) && m.x > 7.0)
                || near(libm::hypot(m.x - 8.0, m.z - 8.0), 2.0))
    });
    blended(&rounded, &chain, &round(2.0), true)
}
