//! A small square prism, 0.0015 square about the z axis and 0.0015 tall from z = 0, and a copy a
//! hundredth wider, 0.001515 square, about the same axis between the same two planes.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let (a, b) = (0.0015 / 2.0, 0.001515 / 2.0);
    let prism = block(s, [-a, -a, 0.0], [a, a, 0.0015])?;
    let copy = block(s, [-b, -b, 0.0], [b, b, 0.0015])?;
    apply(Op::Cut, &copy, &prism)
}
