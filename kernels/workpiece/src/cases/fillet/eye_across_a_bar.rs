//! A bar with an eye across its middle. The bar is the box from (−40, −8, −5) to (40, 8, 5). The
//! eye is the cylinder of radius 14 about the y axis, from y = −8 to y = 8: its ends lie flush with
//! the bar's sides, in the planes y = ±8, and its side stands 9 proud of the bar's top and bottom.
//! Join them.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let bar = block(s, [-40.0, -8.0, -5.0], [40.0, 8.0, 5.0])?;
    let eye = rod(s, 1, [0.0, 0.0], -8.0, 8.0, 14.0, 0.0)?;
    let both = apply(Op::Union, &bar, &eye)?;
    let feet = pick(&both, |_, m, _| {
        near(m.x.abs(), 171f64.sqrt()) && near(m.z.abs(), 5.0)
    });
    blended(&both, &feet, &round(3.0), true)
}
