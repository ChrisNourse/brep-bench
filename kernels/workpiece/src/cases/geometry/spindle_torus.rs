//! A solid spindle torus centered on the origin, about the z axis: the circle through the middle of
//! its tube has radius 3, and the tube has radius 5, more than the middle circle's. The solid is
//! every point within 5 of that circle.
use crate::prelude::*;
use crate::scene::Piece;

pub fn build(s: &mut Scene) -> Built {
    let turned = |s: &mut Scene, start: [f64; 2], pieces: &[(Piece, [f64; 2])]| {
        s.outlined([0.0; 3], upright(), start, pieces)
            .map_err(|why| Grade::Refused(format!("{why:#}")))
    };
    // The arc from the axis out and back to it, around the
    // circle's center on this side of the axis or beyond it.
    let center = 3.0;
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
