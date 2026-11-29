//! A dome made by turning a plane region a full turn about the z axis. The region lies in the xz
//! plane, on the side x ≥ 0, and is bounded by three pieces: the segment of the z axis from (0, 0,
//! 0) to (0, 0, 10); the segment of the x axis from (0, 0, 0) to (9, 0, 0); and the cubic Bézier
//! curve whose four control points are (9, 0, 0), (12, 0, 4), (9, 0, 10) and (0, 0, 10).
use crate::prelude::*;
use crate::scene::Piece;

pub fn build(s: &mut Scene) -> Built {
    let turned = |s: &mut Scene, start: [f64; 2], pieces: &[(Piece, [f64; 2])]| {
        s.outlined([0.0; 3], upright(), start, pieces)
            .map_err(|why| Grade::Refused(format!("{why:#}")))
    };
    let side = Piece::Spline {
        between: vec![[12.0, 4.0], [9.0, 10.0]],
        degree: 3,
        knots: Vec::new(),
        weights: Vec::new(),
    };
    turned(
        s,
        [0.0, 0.0],
        &[
            (Piece::Line, [9.0, 0.0]),
            (side, [0.0, 10.0]),
            (Piece::Line, [0.0, 0.0]),
        ],
    )
}
