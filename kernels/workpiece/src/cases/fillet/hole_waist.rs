//! A square plate from (−10, −10, 0) to (10, 10, 2), with a hole of radius 3 through it on the z
//! axis. Round both circular edges of the hole, the rim on the top face and the rim on the bottom
//! face, each to radius 1: half the plate's thickness.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let plate = block(s, [-10.0, -10.0, 0.0], [10.0, 10.0, 2.0])?;
    let hole = rod(s, 2, [0.0, 0.0], -1.0, 3.0, 3.0, 0.0)?;
    let holed = apply(Op::Cut, &plate, &hole)?;
    let rims = pick(&holed, |_, m, _| {
        near(libm::hypot(m.x, m.y), 3.0) && (near(m.z, 0.0) || near(m.z, 2.0))
    });
    blended(&holed, &rims, &round(1.0), true)
}
