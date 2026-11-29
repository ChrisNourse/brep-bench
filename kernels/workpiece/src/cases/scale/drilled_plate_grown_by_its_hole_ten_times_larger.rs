//! The drilled plate of `offset/drilled-plate-grown-by-its-hole`, ten times larger: the plate from
//! (−100, −100, 0) to (100, 100, 40) with a hole of radius 30 drilled through it along the z axis,
//! grown by 30, exactly the hole's radius: the solid of every point within 30 of the drilled plate.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let plate = block(s, [-100.0, -100.0, 0.0], [100.0, 100.0, 40.0])?;
    let hole = rod(s, 2, [0.0, 0.0], -10.0, 50.0, 30.0, 0.0)?;
    let drilled = apply(Op::Cut, &plate, &hole)?;
    done(thickened(&drilled, 30.0, None, false))
}
