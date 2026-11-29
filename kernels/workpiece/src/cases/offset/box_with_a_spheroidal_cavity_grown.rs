//! The cube from (−10, −10, −10) to (10, 10, 10) with a closed cavity at its middle, the oblate
//! spheroid of `geometry/oblate-spheroid`, (x² + y²)/36 + z²/9 ≤ 1, taken out of it: a solid
//! bounded by the cube's six faces outside and the spheroid's surface inside, facing into the
//! cavity. Grow it by 1: the solid of every point within 1 of it.
use crate::offsets::*;
use crate::prelude::*;
use crate::scene::Piece;

pub fn build(s: &mut Scene) -> Built {
    let cube = block(s, [-10.0; 3], [10.0; 3])?;
    // The spheroid: the half-ellipse x²/36 + z²/9 ≤ 1, x ≥ 0, turned about the z axis, as two
    // rational quadratic quarters.
    let w = std::f64::consts::FRAC_1_SQRT_2;
    let quarter = |corner: [f64; 2]| Piece::Spline {
        between: vec![corner],
        degree: 2,
        knots: Vec::new(),
        weights: vec![1.0, w, 1.0],
    };
    let cavity = setup(s.outlined(
        [0.0; 3],
        upright(),
        [0.0, -3.0],
        &[
            (quarter([6.0, -3.0]), [6.0, 0.0]),
            (quarter([6.0, 3.0]), [0.0, 3.0]),
            (Piece::Line, [0.0, -3.0]),
        ],
    ))?;
    grown(&apply(Op::Cut, &cube, &cavity)?, 1.0)
}
