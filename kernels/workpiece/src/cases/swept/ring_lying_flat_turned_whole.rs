//! The solid a ring fills as it is turned a whole turn about an upright line beside it.
use crate::sweeps::*;
use crate::prelude::*;
use crate::scene::Piece;

pub fn build(_: &mut Scene) -> Built {
    // No sweep of a solid. Turned a whole turn about the z axis, the
    // ring fills every circle about it that it meets: the revolve of its
    // shadow on a half-plane through the axis. At height z its level
    // section is the annulus about (8, 0) between 3 ∓ √(1 − z²), which
    // circles about the axis meet from 5 − √(1 − z²) out to
    // 11 + √(1 − z²): the stadium the case gives.
    let arc = |center: [f64; 2]| Piece::Arc {
        center,
        clockwise: false,
    };
    turned_through(
        [0.0, 0.0],
        [5.0, -1.0],
        &[
            (Piece::Line, [11.0, -1.0]),
            (arc([11.0, 0.0]), [11.0, 1.0]),
            (Piece::Line, [5.0, 1.0]),
            (arc([5.0, 0.0]), [5.0, -1.0]),
        ],
        0.0,
        360.0,
    )
}
