//! The elliptic cylinder x²/100 + y²/4 ≤ 1, the ellipse in the plane z = 0 with semi-axes 10 along
//! x and 2 along y, extruded straight up to z = 10, grown by 1: the solid of every point within 1
//! of it. It is `offset/elliptic-cylinder-grown` with a flatter ellipse.
use crate::offsets::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let unit = rod(s, 2, [0.0, 0.0], 0.0, 10.0, 1.0, 0.0)?;
    grown(&stretched(&unit, [10.0, 2.0, 1.0])?, 1.0)
}
