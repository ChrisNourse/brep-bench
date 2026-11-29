//! A curved block with a notch cut into it by a bull-nose mill swung partway into it.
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
    let arc = |center: [f64; 2]| Piece::Arc {
        center,
        clockwise: false,
    };
    let mill = setup(s.outlined(
        [10.0, 0.0, 0.0],
        upright(),
        [0.0, -0.5],
        &[
            (Piece::Line, [0.7, -0.5]),
            (arc([0.7, -0.2]), [1.0, -0.2]),
            (Piece::Line, [1.0, 0.5]),
            (Piece::Line, [0.0, 0.5]),
            (Piece::Line, [0.0, -0.5]),
        ],
    ))?;
    let mut swept = turned_through(
        [0.0, 0.0],
        [9.3, -0.5],
        &[
            (Piece::Line, [10.7, -0.5]),
            (arc([10.7, -0.2]), [11.0, -0.2]),
            (Piece::Line, [11.0, 0.5]),
            (Piece::Line, [9.0, 0.5]),
            (Piece::Line, [9.0, -0.2]),
            (arc([9.3, -0.2]), [9.3, -0.5]),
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
