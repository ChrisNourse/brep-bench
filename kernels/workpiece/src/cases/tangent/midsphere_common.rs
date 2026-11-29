//! A cube of side 10 centered on the origin, from (−5, −5, −5) to (5, 5, 5), and a ball centered on
//! the origin of radius 5√2, the distance from the center to the middle of an edge. The sphere
//! touches each of the cube's twelve edges at its midpoint, from inside the edge's two faces, and
//! the cube's eight corners stick out of the ball.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = block(s, [-5.0; 3], [5.0; 3])?;
    let b = ball(s, [0.0; 3], 5.0 * 2.0_f64.sqrt(), ID)?;
    apply(Op::Intersect, &a, &b)
}
