//! A small cube, of side 0.0015, from the origin to (0.0015, 0.0015, 0.0015), united with a copy of
//! itself raised by 0.000015 along z: a hundredth of its side.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = block(s, [0.0; 3], [0.0015; 3])?;
    let b = block(s, [0.0, 0.0, 0.000015], [0.0015, 0.0015, 0.001515])?;
    apply(Op::Union, &a, &b)
}
