//! A thick disc, counterbored, with a countersunk hole drilled from the counterbore's floor so
//! close to its wall that the hole and its countersink reach under the wall.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let disc = rod(s, 2, [0.0, 0.0], -20.0, 20.0, 100.0, 0.0)?;
    let counterbore = rod(s, 2, [0.0, 0.0], 0.0, 21.0, 60.0, 0.0)?;
    let hole = rod(s, 2, [59.9, 0.0], -15.0, 0.0, 3.5, 0.0)?;
    // The cone of 90° from its point 4 under the floor up to the
    // circle of radius 4 on it, about the hole's axis.
    let countersink = made(cone(s, -4.0, 0.0, 4.0)?.moved(&|p| p + Point3::new(59.9, 0.0, 0.0)))?;
    let bored = apply(Op::Cut, &disc, &counterbore)?;
    let drilled = apply(Op::Cut, &bored, &hole)?;
    apply(Op::Cut, &drilled, &countersink)
}
