//! A curved block with a notch cut down into it by a mill with a domed end swung partway into it.
use crate::sweeps::*;
use crate::prelude::*;
use crate::scene::Piece;

pub fn build(s: &mut Scene) -> Built {
    // No sweep of a solid. The mill is round about an upright line, so
    // every circle about the z axis meets it in one arc that the plane
    // y = 0 halves: what it passes through turning from −140° to 30° is
    // the mill where it starts and where it stops, and between them its
    // section by that plane turned through the whole turn.
    let sector = ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?;
    // The rim, where the sphere of radius 2 about (10, 0, 1.2) meets the
    // cylinder of radius 1.
    let rim = 1.2 - 3.0_f64.sqrt();
    let arc = |center: [f64; 2]| Piece::Arc {
        center,
        clockwise: false,
    };
    let mill = setup(s.outlined(
        [10.0, 0.0, 0.0],
        upright(),
        [0.0, -0.8],
        &[
            (arc([0.0, 1.2]), [1.0, rim]),
            (Piece::Line, [1.0, 3.0]),
            (Piece::Line, [0.0, 3.0]),
            (Piece::Line, [0.0, -0.8]),
        ],
    ))?;
    let mut swept = turned_through(
        [0.0, 0.0],
        [9.0, rim],
        &[
            (arc([10.0, 1.2]), [11.0, rim]),
            (Piece::Line, [11.0, 3.0]),
            (Piece::Line, [9.0, 3.0]),
            (Piece::Line, [9.0, rim]),
        ],
        -140.0,
        170.0,
    )?;
    for at in [-140.0_f64, 30.0] {
        let turn = rotation_z(at.to_radians());
        swept = apply(Op::Union, &swept, &placed(&mill, &|p| turn * p)?)?;
    }
    apply(Op::Cut, &sector, &swept)
}
