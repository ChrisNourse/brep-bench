//! A curved block with a notch cut into it by a ring lying flat, swung partway into it.
use crate::sweeps::*;
use crate::prelude::*;
use crate::scene::Piece;

pub fn build(s: &mut Scene) -> Built {
    // No sweep of a solid. A circle about the z axis meets the ring in
    // one or two arcs, either side of its hole, never more than a few
    // degrees across; turned through 170° their sweeps run into one
    // another, so the ring sweeps what it does with its hole filled. That
    // is round about an upright line, and every circle about the z axis
    // meets it in one arc that the plane y = 0 halves: what it passes
    // through is the filled ring where it starts and where it stops, and
    // between them its section by that plane, a stadium, turned through
    // the whole turn.
    let sector = ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?;
    let arc = |center: [f64; 2]| Piece::Arc {
        center,
        clockwise: false,
    };
    let filled = setup(s.outlined(
        [10.0, 0.0, 0.0],
        upright(),
        [0.0, -0.4],
        &[
            (Piece::Line, [1.0, -0.4]),
            (arc([1.0, 0.0]), [1.0, 0.4]),
            (Piece::Line, [0.0, 0.4]),
            (Piece::Line, [0.0, -0.4]),
        ],
    ))?;
    let mut swept = turned_through(
        [0.0, 0.0],
        [9.0, -0.4],
        &[
            (Piece::Line, [11.0, -0.4]),
            (arc([11.0, 0.0]), [11.0, 0.4]),
            (Piece::Line, [9.0, 0.4]),
            (arc([9.0, 0.0]), [9.0, -0.4]),
        ],
        -140.0,
        170.0,
    )?;
    for at in [-140.0_f64, 30.0] {
        let turn = rotation_z(at.to_radians());
        swept = apply(Op::Union, &swept, &placed(&filled, &|p| turn * p)?)?;
    }
    apply(Op::Cut, &sector, &swept)
}
