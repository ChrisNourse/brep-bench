//! A block, the box from (−10, −10, 0) to (10, 10, 10), with a blind bore of radius 4 about the z
//! axis sunk from its top down to a flat floor at z = 4. The concave edge where the floor meets the
//! bore's wall is rounded to radius 1: the round is a quarter of a torus whose tube has radius 1
//! about the circle of radius 3 at z = 5, tangent to the floor along the circle of radius 3 and to
//! the wall along the circle at z = 5.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let block = block(s, [-10.0, -10.0, 0.0], [10.0, 10.0, 10.0])?;
    let bore = rod(s, 2, [0.0, 0.0], 4.0, 11.0, 4.0, 0.0)?;
    let bored = apply(Op::Cut, &block, &bore)?;
    let floor = pick(&bored, |_, m, _| near(m.z, 4.0) && near(radius(m), 4.0));
    let rounded = blended(&bored, &floor, &round(1.0), true)?;
    let fillet = faces_at(&rounded, |p| on_tube(p, 3.0, 5.0, 1.0));
    deleted(&rounded, &fillet)
}
