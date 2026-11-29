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
    // Everything straight under the saddle, down to a plane under all of it (its corners come
    // down to z = -2.5); the drum, from its floor at z = 0, takes what is within 8 of the axis.
    let saddle = saddle.map_err(|e| Grade::Crashed(format!("setup: {e}")))?;
    let under = workpiece_boolean::under("block", &saddle, Point3::new(0.0, 0.0, -5.0), Point3::Z)
        .map_err(|why| Grade::Refused(why.to_string()))?;
    let round = rod(s, 2, [0.0, 0.0], 0.0, 30.0, 8.0, 0.3)?;
    let drum = apply(Op::Intersect, &under, &round)?;
    let bore = rod(s, 2, [0.0, 0.0], -1.0, 30.0, 3.0, 0.7)?;
    apply(Op::Cut, &drum, &bore)
}
