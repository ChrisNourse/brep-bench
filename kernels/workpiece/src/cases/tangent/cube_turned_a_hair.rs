//! A cube of side 10 from (−5, −5, 0) to (5, 5, 10), united with a copy of itself turned 0.001°
//! about the z axis.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = block(s, [-5.0, -5.0, 0.0], [5.0, 5.0, 10.0])?;
    let b = setup(s.cube(
        [0.0, 0.0, 5.0],
        [10.0; 3],
        rotation_z(0.001_f64.to_radians()),
    ))?;
    apply(Op::Union, &a, &b)
}
