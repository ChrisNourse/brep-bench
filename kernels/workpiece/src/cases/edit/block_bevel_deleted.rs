//! A block, the box from the origin to (20, 10, 10), with the edge where its top, z = 10, meets its
//! side x = 20 beveled 3 back on each face: the bevel is the plane through the lines x = 17, z = 10
//! and x = 20, z = 7. The beveled block is the pentagon through (0, 0), (20, 0), (20, 7), (17, 10)
//! and (0, 10) in the plane y = 0, its corners given as (x, z), extruded 10 along +y.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let block = block(s, [0.0; 3], [20.0, 10.0, 10.0])?;
    let edge = pick(&block, |a, _, b| {
        near(a.z, 10.0) && near(b.z, 10.0) && near(a.x, 20.0) && near(b.x, 20.0)
    });
    let beveled = blended(&block, &edge, &flat(3.0, 3.0), true)?;
    let bevel = faces_at(&beveled, |p| near(p.x + p.z, 27.0));
    deleted(&beveled, &bevel)
}
