//! A solid made by turning a plane region a full turn about the z axis. The region lies in the xz
//! plane, on the side x ≥ 0, between the segment of the z axis from (0, 0, −10) to (0, 0, 10) and a
//! rational quadratic B-spline curve joining the same two points.
use crate::prelude::*;
use crate::scene::Piece;

pub fn build(s: &mut Scene) -> Built {
    let turned = |s: &mut Scene, start: [f64; 2], pieces: &[(Piece, [f64; 2])]| {
        s.outlined([0.0; 3], upright(), start, pieces)
            .map_err(|why| Grade::Refused(format!("{why:#}")))
    };
    let w = std::f64::consts::FRAC_1_SQRT_2;
    let half = Piece::Spline {
        between: vec![[6.0, -10.0], [6.0, 0.0], [6.0, 10.0]],
        degree: 2,
        knots: vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0],
        weights: vec![1.0, w, 1.0, w, 1.0],
    };
    turned(
        s,
        [0.0, -10.0],
        &[(half, [0.0, 10.0]), (Piece::Line, [0.0, -10.0])],
    )
}
