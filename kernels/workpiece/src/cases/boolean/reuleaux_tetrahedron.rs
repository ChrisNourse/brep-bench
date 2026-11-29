//! Four balls of radius 10, centered at the vertices of a regular tetrahedron of side 10:
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let r3 = 3.0_f64.sqrt();
    let corners = [
        [0.0, 0.0, 0.0],
        [10.0, 0.0, 0.0],
        [5.0, 5.0 * r3, 0.0],
        [5.0, 5.0 * r3 / 3.0, 10.0 * (2.0_f64 / 3.0).sqrt()],
    ];
    let mut all = ball(s, corners[0], 10.0, ID)?;
    for at in &corners[1..] {
        let next = ball(s, *at, 10.0, ID)?;
        all = apply(Op::Intersect, &all, &next)?;
    }
    Ok(all)
}
