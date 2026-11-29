//! A plate from the origin to (20, 10, 2). Round the two edges of its face y = 10 that run along x,
//! the one at z = 0 and the one at z = 2, each to radius 0.9999.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let plate = block(s, [0.0; 3], [20.0, 10.0, 2.0])?;
    let along = pick(&plate, |_, m, _| {
        near(m.y, 10.0) && (near(m.z, 0.0) || near(m.z, 2.0))
    });
    blended(&plate, &along, &round(0.9999), true)
}
