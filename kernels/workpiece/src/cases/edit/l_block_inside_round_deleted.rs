//! An L-shaped block: the outline through (0, 0), (20, 0), (20, 5), (5, 5), (5, 15) and (0, 15) in
//! the xy plane, extruded 8 along +z. Its inside corner, the concave edge along the line x = 5, y =
//! 5, is rounded to radius 2: the round is a quarter cylinder whose axis is the line x = 7, y = 7,
//! tangent to the face x = 5 along y = 7 and to the face y = 5 along x = 7. It fills the corner.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let l = l_plate(s)?;
    let corner = pick(&l, |a, _, b| {
        near(a.x, 5.0) && near(a.y, 5.0) && near(b.x, 5.0) && near(b.y, 5.0)
    });
    let rounded = blended(&l, &corner, &round(2.0), true)?;
    let fillet = faces_at(&rounded, |p| near(libm::hypot(p.x - 7.0, p.y - 7.0), 2.0));
    deleted(&rounded, &fillet)
}
