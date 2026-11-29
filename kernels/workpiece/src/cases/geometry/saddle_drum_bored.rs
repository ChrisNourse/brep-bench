//! The drum of `geometry/saddle-drum`, bored through along its axis: every point with 9 ≤ x² + y² ≤
//! 64 and 0 ≤ z ≤ 10 + xy/8.
use crate::prelude::*;
use workpiece_core::world::topo::NurbsSurface;

pub fn build(s: &mut Scene) -> Built {
    let saddle = NurbsSurface::bilinear(
        Point3::new(-10.0, -10.0, 22.5),
        Point3::new(10.0, -10.0, -2.5),
        Point3::new(-10.0, 10.0, -2.5),
        Point3::new(10.0, 10.0, 22.5),
    );
    let under = handmade(saddle.and_then(hand::under))?;
    let round = rod(s, 2, [0.0, 0.0], -5.0, 30.0, 8.0, 0.3)?;
    let drum = apply(Op::Intersect, &under, &round)?;
    let bore = rod(s, 2, [0.0, 0.0], -1.0, 30.0, 3.0, 0.7)?;
    apply(Op::Cut, &drum, &bore)
}
