//! A square plate with a round post standing across its edge, drilled through the post, both rims
//! of the hole chamfered.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let plate = block(s, [-50.0, -50.0, 0.0], [50.0, 50.0, 20.0])?;
    let post = rod(s, 2, [45.0, 0.0], 0.0, 40.0, 15.0, 0.0)?;
    let both = apply(Op::Union, &plate, &post)?;
    let hole = rod(s, 2, [45.0, 0.0], -1.0, 41.0, 6.0, 0.0)?;
    let drilled = apply(Op::Cut, &both, &hole)?;
    let rims = pick(&drilled, |_, m, _| {
        near(libm::hypot(m.x - 45.0, m.y), 6.0) && (near(m.z, 0.0) || near(m.z, 40.0))
    });
    blended(&drilled, &rims, &flat(1.5, 1.5), true)
}
