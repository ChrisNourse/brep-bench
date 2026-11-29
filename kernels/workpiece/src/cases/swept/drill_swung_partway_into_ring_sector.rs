//! A curved block with a notch cut down into it by a drill swung partway into it.
use crate::sweeps::*;
use crate::prelude::*;
use crate::scene::Piece;

pub fn build(s: &mut Scene) -> Built {
    // No sweep of a solid. The drill is round about an upright line, so
    // every circle about the z axis meets it in one arc that the plane
    // y = 0 halves: what it passes through turning from −140° to 30° is
    // the drill where it starts and where it stops, and between them its
    // section by that plane turned through the whole turn.
    let sector = ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?;
    let rim = -0.8 + 1.0 / 59.0_f64.to_radians().tan();
    let drill = setup(s.turned(
        [10.0, 0.0, 0.0],
        upright(),
        &[[0.0, -0.8], [1.0, rim], [1.0, 3.0], [0.0, 3.0]],
        None,
        None,
    ))?;
    let mut swept = turned_through(
        [0.0, 0.0],
        [10.0, -0.8],
        &[
            (Piece::Line, [11.0, rim]),
            (Piece::Line, [11.0, 3.0]),
            (Piece::Line, [9.0, 3.0]),
            (Piece::Line, [9.0, rim]),
            (Piece::Line, [10.0, -0.8]),
        ],
        -140.0,
        170.0,
    )?;
    for at in [-140.0_f64, 30.0] {
        let turn = rotation_z(at.to_radians());
        swept = apply(Op::Union, &swept, &placed(&drill, &|p| turn * p)?)?;
    }
    apply(Op::Cut, &sector, &swept)
}
