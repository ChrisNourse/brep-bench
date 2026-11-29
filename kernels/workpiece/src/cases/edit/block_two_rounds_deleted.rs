//! A block, the box from the origin to (20, 10, 10), with the two long edges of its top rounded to
//! radius 2: the edge where the top, z = 10, meets the side y = 0, and the one where it meets the
//! side y = 10. Each round is a quarter cylinder: the first about the line y = 2, z = 8, tangent to
//! the top along y = 2 and to its side along z = 8; the second about the line y = 8, z = 8, tangent
//! to the top along y = 8 and to its side along z = 8.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let block = block(s, [0.0; 3], [20.0, 10.0, 10.0])?;
    let edges = pick(&block, |a, _, b| {
        near(a.z, 10.0) && near(b.z, 10.0) && near(a.y, b.y) && !near(a.x, b.x)
    });
    let rounded = blended(&block, &edges, &round(2.0), true)?;
    let rounds = faces_at(&rounded, |p| {
        near(libm::hypot(p.y - 2.0, p.z - 8.0), 2.0) || near(libm::hypot(p.y - 8.0, p.z - 8.0), 2.0)
    });
    deleted(&rounded, &rounds)
}
