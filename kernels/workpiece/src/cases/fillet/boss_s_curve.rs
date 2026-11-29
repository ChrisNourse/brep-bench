//! A square plate from (−20, −20, 0) to (20, 20, 4), and a round boss on it: a cylinder of radius 5
//! on the z axis standing on the plate's top face, from z = 4 to z = 8, joined to the plate into
//! one solid.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let plate = block(s, [-20.0, -20.0, 0.0], [20.0, 20.0, 4.0])?;
    let boss = rod(s, 2, [0.0, 0.0], 4.0, 8.0, 5.0, 0.0)?;
    let both = apply(Op::Union, &plate, &boss)?;
    let rings = pick(&both, |_, m, _| {
        (near(m.z, 8.0) || near(m.z, 4.0)) && near(libm::hypot(m.x, m.y), 5.0)
    });
    blended(&both, &rings, &round(2.0), true)
}
