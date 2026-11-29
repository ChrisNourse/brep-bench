//! A cube of side 10 centered on the origin, from (−5, −5, −5) to (5, 5, 5), united with a solid
//! cylinder of radius 5 on the x axis, from x = −10 to x = 10.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = block(s, [-5.0; 3], [5.0; 3])?;
    let b = rod(s, 0, [0.0, 0.0], -10.0, 10.0, 5.0, 0.3)?;
    apply(Op::Union, &a, &b)
}
