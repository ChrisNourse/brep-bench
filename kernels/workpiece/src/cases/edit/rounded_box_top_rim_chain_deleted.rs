//! A block, the box from the origin to (20, 12, 8), with its four upright edges rounded to radius 3,
//! so its outline is a rectangle with quarter circles of radius 3 at its corners. Then the whole rim
//! of its top, z = 8, is rounded to radius 1: four quarter cylinders along the straight sides, each
//! about a line 1 in from its side and 1 below the top, and four pieces of tori at the corners, each
//! about a quarter circle of radius 2 at z = 7 centered on the corner's upright axis. The eight run
//! into one another tangentially, a closed chain round the top.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let block = block(s, [0.0; 3], [20.0, 12.0, 8.0])?;
    let upright = pick(&block, |a, _, b| !near(a.z, b.z));
    let rounded = blended(&block, &upright, &round(3.0), true)?;
    let rim = pick(&rounded, |a, m, b| {
        near(a.z, 8.0) && near(m.z, 8.0) && near(b.z, 8.0)
    });
    let chained = blended(&rounded, &rim, &round(1.0), true)?;
    // The flats and the corner cylinders stay; the chain is the rest.
    let axes = [[3.0, 3.0], [17.0, 3.0], [17.0, 9.0], [3.0, 9.0]];
    let kept = faces_at(&chained, |p| {
        near(p.x, 0.0)
            || near(p.x, 20.0)
            || near(p.y, 0.0)
            || near(p.y, 12.0)
            || near(p.z, 0.0)
            || near(p.z, 8.0)
            || axes
                .iter()
                .any(|a| near(libm::hypot(p.x - a[0], p.y - a[1]), 3.0))
    });
    deleted(&chained, &others(&chained, &kept))
}
