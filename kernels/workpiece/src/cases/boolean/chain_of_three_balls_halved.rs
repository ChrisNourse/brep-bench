//! The chain of `boolean/chain-of-three-balls` (balls of radius 5, 4 and 3 centered on the origin,
//! (7, 0, 0) and (10, 4, 0), united one after another), cut by the plane z = 0 through all three
//! centers: keep the part with z ≥ 0.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = ball(s, [0.0; 3], 5.0, ID)?;
    let b = ball(s, [7.0, 0.0, 0.0], 4.0, ID)?;
    let c = ball(s, [10.0, 4.0, 0.0], 3.0, ID)?;
    let chain = apply(Op::Union, &apply(Op::Union, &a, &b)?, &c)?;
    // What of it is behind the plane z = 0 seen from below.
    done(workpiece_shape::halves(&chain, Point3::ZERO, -Point3::Z)).map(|[_, above]| above)
}
