//! The inner part of a spindle torus: a lemon, pointed at both ends. In the xz plane take the
//! circle of radius 5 centered at (−3, 0, 0), and the part of its disk with x ≥ 0: a circular
//! segment, cut off by the z axis as its chord, from (0, 0, −4) to (0, 0, 4), and reaching out to
//! (2, 0, 0). Turn it a whole turn about the z axis.
use crate::prelude::*;
use crate::scene::Piece;

pub fn build(s: &mut Scene) -> Built {
    let turned = |s: &mut Scene, start: [f64; 2], pieces: &[(Piece, [f64; 2])]| {
        s.outlined([0.0; 3], upright(), start, pieces)
            .map_err(|why| Grade::Refused(format!("{why:#}")))
    };
    // The arc from the axis out and back to it, around the
    // circle's center on this side of the axis or beyond it.
    let center = -3.0;
    let arc = Piece::Arc {
        center: [center, 0.0],
        clockwise: false,
    };
    turned(
        s,
        [0.0, -4.0],
        &[(arc, [0.0, 4.0]), (Piece::Line, [0.0, -4.0])],
    )
}
