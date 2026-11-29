//! Two balls a million from the origin, united: a ball of radius 5 centered on (600000, −800000,
//! 0), and a ball of radius 4 centered on (600002, −799997, 6), 7 from the first along the
//! direction (2, 3, 6)/7, which no axis lines up with.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = ball(s, [600000.0, -800000.0, 0.0], 5.0, ID)?;
    let b = ball(s, [600002.0, -799997.0, 6.0], 4.0, ID)?;
    apply(Op::Union, &a, &b)
}
