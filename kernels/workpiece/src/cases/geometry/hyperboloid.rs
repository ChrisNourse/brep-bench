//! The solid inside a hyperboloid of one sheet about the z axis, between the planes z = −6 and z =
//! 6: every point with x² + y² ≤ 16(1 + z²/36) and −6 ≤ z ≤ 6. Its waist, in the plane z = 0, is a
//! circle of radius 4; it flares to a circle of radius 4√2 at each end, which is flat.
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
    // The hyperbola x = 4 cosh t, z = 6 sinh t between sinh t =
    // ±1 is one conic piece: its middle control point where the
    // tangents at its ends meet, weighing cosh of half the way.
    let reach = 4.0 * 2f64.sqrt();
    turned(
        s,
        [0.0, -6.0],
        &[
            (Piece::Line, [reach, -6.0]),
            (conic([2.0 * 2f64.sqrt(), 0.0], 2f64.sqrt()), [reach, 6.0]),
            (Piece::Line, [0.0, 6.0]),
            (Piece::Line, [0.0, -6.0]),
        ],
    )
}
