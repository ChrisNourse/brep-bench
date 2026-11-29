//! A block from the origin to (10, 4, 6). Chamfer the two edges of its top face z = 6 that run
//! along x, the one at y = 0 and the one at y = 4, each with the same distance 2 on both of its
//! faces: half the top face's width of 4.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let slab = block(s, [0.0; 3], [10.0, 4.0, 6.0])?;
    let along = pick(&slab, |_, m, _| {
        near(m.z, 6.0) && (near(m.y, 0.0) || near(m.y, 4.0))
    });
    let shape = flat(2.0, 2.0);
    blended(&slab, &along, &shape, true)
}
