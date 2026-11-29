//! The elliptic cylinder of `geometry/elliptic-cylinder`, the ellipse x²/25 + y²/9 ≤ 1 in the plane
//! z = 0 extruded straight up to z = 10, shrunk by 2.5: the solid of every point at least 2.5 from
//! its outside.
use crate::offsets::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let unit = rod(s, 2, [0.0, 0.0], 0.0, 10.0, 1.0, 0.0)?;
    grown(&stretched(&unit, [5.0, 3.0, 1.0])?, -2.5)
}
