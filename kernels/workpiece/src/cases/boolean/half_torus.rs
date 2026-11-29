//! A torus about the z axis, centered on the origin, whose tube's center circle has radius 10 and
//! whose tube has radius 2. Cut away everything where x < 0.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let far = 100.0;
    let a = torus(s, 10.0, 2.0, 0.0)?;
    let b = block(s, [-far, -far, -far], [0.0, far, far])?;
    apply(Op::Cut, &a, &b)
}
