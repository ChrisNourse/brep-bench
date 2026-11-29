//! A plate with a round lug on one long side, the lug blended into the side, and the plate's bottom
//! rim rounded all the way round, over the lug and its blends.
use crate::blends::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let plate = block(s, [-40.0, -25.0, 0.0], [40.0, 25.0, 13.0])?;
    let corners = pick(&plate, |a, _, b| !near(a.z, b.z));
    let plate = blended(&plate, &corners, &round(10.0), true)?;
    let lug = rod(s, 2, [0.0, 25.0], 0.0, 13.0, 9.0, 0.0)?;
    let both = apply(Op::Union, &plate, &lug)?;
    let feet = pick(&both, |a, m, b| {
        !near(a.z, b.z) && near(m.y, 25.0) && near(m.x.abs(), 9.0)
    });
    let blended_lug = blended(&both, &feet, &round(8.0), true)?;
    let rim = level(&blended_lug, 0.0);
    blended(&blended_lug, &rim, &round(2.0), true)
}
