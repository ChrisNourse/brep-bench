//! Two halves of the solid torus about the z axis whose tube's middle circle has radius 10 in the
//! xy plane and whose tube has radius 3: the first is the half with z ≥ 0, the second the half with
//! x ≥ 0. Unite them.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let far = 100.0;
    let first = torus(s, 10.0, 3.0, 0.0)?;
    let below = block(s, [-far, -far, -far], [far, far, 0.0])?;
    let first = apply(Op::Cut, &first, &below)?;
    let second = torus(s, 10.0, 3.0, FRAC_PI_2)?;
    let behind = block(s, [-far, -far, -far], [0.0, far, far])?;
    let second = apply(Op::Cut, &second, &behind)?;
    apply(Op::Union, &first, &second)
}
