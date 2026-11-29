//! A stepped shaft on the z axis, the solid swept by turning a section in the xz plane a full turn
//! about the z axis. In the xz plane (the first number is x and the second z), the section's
//! outline runs:
use crate::prelude::*;
use crate::scene::Piece;

pub fn build(s: &mut Scene) -> Built {
    let round = Piece::Arc {
        center: [16.0, 64.0],
        clockwise: true,
    };
    s.outlined(
        [0.0; 3],
        upright(),
        [0.0, 0.0],
        &[
            (Piece::Line, [20.0, 0.0]),
            (Piece::Line, [20.0, 60.0]),
            (Piece::Line, [16.0, 60.0]),
            (round, [12.0, 64.0]),
            (Piece::Line, [12.0, 160.0]),
            (Piece::Line, [0.0, 160.0]),
            (Piece::Line, [0.0, 0.0]),
        ],
    )
    .map_err(|why| Grade::Refused(format!("{why:#}")))
}
