//! A plate from (−30, −30, 0) to (30, 30, 4) with a hole of radius 20 drilled through it along the
//! z axis, grown by 20, exactly the hole's radius: the solid of every point within 20 of the
//! drilled plate. It is `offset/drilled-plate-grown-by-its-hole` with a hole much wider than the
//! plate is thick.
use crate::offsets::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let plate = block(s, [-30.0, -30.0, 0.0], [30.0, 30.0, 4.0])?;
    let hole = rod(s, 2, [0.0, 0.0], -1.0, 5.0, 20.0, 0.0)?;
    grown(&apply(Op::Cut, &plate, &hole)?, 20.0)
}
