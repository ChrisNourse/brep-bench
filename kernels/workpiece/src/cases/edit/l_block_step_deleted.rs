//! An L-shaped block: the outline through (0, 0), (20, 0), (20, 5), (5, 5), (5, 15) and (0, 15) in
//! the xy plane, extruded 8 along +z. Its step is two faces: the riser x = 5, from y = 5 to y = 15,
//! and the tread y = 5, from x = 5 to x = 20, meeting in the inside edge along x = 5, y = 5.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let l = l_plate(s)?;
    let step = faces_at(&l, |p| near(p.x, 5.0) || near(p.y, 5.0));
    deleted(&l, &step)
}
