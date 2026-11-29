//! A cylinder of radius 5 on the z axis, from z = 0 to z = 10. Round the circle where its side
//! meets its top unequally: 1 in across the top and 3 down the side, with a section that is a
//! quarter ellipse.
use crate::prelude::*;
use crate::scene::Piece;
use std::f64::consts::FRAC_1_SQRT_2;

pub fn build(s: &mut Scene) -> Built {
    // The kernel's rounds are circular, conic or curvature-matched, of
    // one size across both faces: this one, 1 across the top and 3 down
    // the side as a quarter ellipse, is turned as its section instead.
    // The quarter ellipse is the rational quadratic from (5, 7) by the
    // corner (5, 10) to (4, 10).
    let quarter = Piece::Spline {
        between: vec![[5.0, 10.0]],
        degree: 2,
        knots: Vec::new(),
        weights: vec![1.0, FRAC_1_SQRT_2, 1.0],
    };
    setup(s.outlined(
        [0.0; 3],
        upright(),
        [0.0, 0.0],
        &[
            (Piece::Line, [5.0, 0.0]),
            (Piece::Line, [5.0, 7.0]),
            (quarter, [4.0, 10.0]),
            (Piece::Line, [0.0, 10.0]),
            (Piece::Line, [0.0, 0.0]),
        ],
    ))
}
