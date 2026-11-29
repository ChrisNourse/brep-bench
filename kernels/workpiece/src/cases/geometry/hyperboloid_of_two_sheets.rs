//! The solid inside one sheet of a hyperboloid of two sheets about the z axis, below the plane z =
//! 6: every point with z ≥ 3√(1 + (x² + y²)/16) and z ≤ 6.
use crate::prelude::*;
use crate::scene::Piece;

pub fn build(s: &mut Scene) -> Built {
    let turned = |s: &mut Scene, start: [f64; 2], pieces: &[(Piece, [f64; 2])]| {
        s.outlined([0.0; 3], upright(), start, pieces)
            .map_err(|why| Grade::Refused(format!("{why:#}")))
    };
    // One weighted quadratic piece through the control point `through`.
    let conic = |through: [f64; 2], weight: f64| Piece::Spline {
        between: vec![through],
        degree: 2,
        knots: Vec::new(),
        weights: vec![1.0, weight, 1.0],
    };
    // z = 3 cosh t, x = 4 sinh t from the vertex to cosh t = 2.
    let reach = 4.0 * 3f64.sqrt();
    turned(
        s,
        [0.0, 3.0],
        &[
            (conic([4.0 / 3f64.sqrt(), 3.0], 1.5f64.sqrt()), [reach, 6.0]),
            (Piece::Line, [0.0, 6.0]),
            (Piece::Line, [0.0, 3.0]),
        ],
    )
}
