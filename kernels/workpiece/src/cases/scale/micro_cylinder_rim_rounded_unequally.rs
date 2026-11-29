//! The cylinder of `fillet/elliptic-section-cylinder-rim` at a hundredth of its size: a pin a tenth
//! of a millimetre across, if a unit is a millimetre.
use crate::prelude::*;
use crate::scene::Piece;

pub fn build(s: &mut Scene) -> Built {
    // The pin's half section, its corner rounded by the quarter of the
    // ellipse about (0.04, 0.07) of semi-axes 0.01 across and 0.03 up
    // (one rational quadratic), turned about the axis.
    let w = std::f64::consts::FRAC_1_SQRT_2;
    let quarter = Piece::Spline {
        between: vec![[0.05, 0.1]],
        degree: 2,
        knots: Vec::new(),
        weights: vec![1.0, w, 1.0],
    };
    setup(s.outlined(
        [0.0; 3],
        upright(),
        [0.0, 0.0],
        &[
            (Piece::Line, [0.05, 0.0]),
            (Piece::Line, [0.05, 0.07]),
            (quarter, [0.04, 0.1]),
            (Piece::Line, [0.0, 0.1]),
            (Piece::Line, [0.0, 0.0]),
        ],
    ))
}
