//! A solid made by turning a plane region a full turn about the z axis. The region lies in the xz
//! plane, on the side x ≥ 0, and is bounded by three pieces: the segment of the z axis from (0, 0,
//! −5) to (0, 0, 10); the segment from (0, 0, −5) to (5√3, 0, −5); and a rational quadratic Bézier
//! curve, one segment, from (5√3, 0, −5) to (0, 0, 10).
use crate::prelude::*;
use crate::scene::Piece;

pub fn build(s: &mut Scene) -> Built {
    let turned = |s: &mut Scene, start: [f64; 2], pieces: &[(Piece, [f64; 2])]| {
        s.outlined([0.0; 3], upright(), start, pieces)
            .map_err(|why| Grade::Refused(format!("{why:#}")))
    };
    let low = 5.0 * 3f64.sqrt();
    let arc = Piece::Spline {
        between: vec![[2.0 * low, 10.0]],
        degree: 2,
        knots: Vec::new(),
        weights: vec![1.0, 0.5, 1.0],
    };
    turned(
        s,
        [0.0, -5.0],
        &[
            (Piece::Line, [low, -5.0]),
            (arc, [0.0, 10.0]),
            (Piece::Line, [0.0, -5.0]),
        ],
    )
}
