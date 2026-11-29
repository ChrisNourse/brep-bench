//! A plate, the cylinder of radius 8 on the z axis from z = −4 to z = 0, with a boss standing on it,
//! the cylinder of radius 3 from z = 0 to z = 8. The concave edge where the boss meets the plate, the
//! circle of radius 3 at z = 0, is rounded to radius 1: the round is a quarter of a torus whose tube
//! has radius 1 about the circle of radius 4 at z = 1, tangent to the plate's top along the circle of
//! radius 4 and to the boss's side along the circle at z = 1.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let plate = rod(s, 2, [0.0, 0.0], -4.0, 0.0, 8.0, 0.0)?;
    let boss = rod(s, 2, [0.0, 0.0], 0.0, 8.0, 3.0, 0.0)?;
    let bossed = apply(Op::Union, &plate, &boss)?;
    let root = pick(&bossed, |_, m, _| near(m.z, 0.0) && near(radius(m), 3.0));
    let rounded = blended(&bossed, &root, &round(1.0), true)?;
    let fillet = faces_at(&rounded, |p| on_tube(p, 4.0, 1.0, 1.0));
    deleted(&rounded, &fillet)
}
