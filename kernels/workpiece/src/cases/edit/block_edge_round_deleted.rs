//! A block, the box from the origin to (20, 10, 10), with the edge where its top, z = 10, meets its
//! side x = 20 rounded to radius 2: the round is a quarter cylinder whose axis is the line x = 18, z
//! = 8, tangent to the top along x = 18 and to the side along z = 8.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let block = block(s, [0.0; 3], [20.0, 10.0, 10.0])?;
    let edge = pick(&block, |a, _, b| {
        near(a.z, 10.0) && near(b.z, 10.0) && near(a.x, 20.0) && near(b.x, 20.0)
    });
    let rounded = blended(&block, &edge, &round(2.0), true)?;
    let fillet = faces_at(&rounded, |p| near(libm::hypot(p.x - 18.0, p.z - 8.0), 2.0));
    deleted(&rounded, &fillet)
}
