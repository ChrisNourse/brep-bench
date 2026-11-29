//! A small cube, of side 0.001, from the origin to (0.001, 0.001, 0.001), and a copy of itself
//! turned 1.2° about the z axis, the line of one of the cube's own edges: the part common to both.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = block(s, [0.0; 3], [0.001; 3])?;
    let b = a
        .moved(&|p| rotation_z(1.2_f64.to_radians()) * p)
        .map_err(|why| Grade::Crashed(format!("setup: {why}")))?;
    apply(Op::Intersect, &a, &b)
}
