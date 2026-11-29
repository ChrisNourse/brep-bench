//! The solid a ball fills as it is swung partway about an upright line that passes through it.
use crate::sweeps::*;
use crate::prelude::*;
use crate::scene::Piece;

pub fn build(s: &mut Scene) -> Built {
    // No sweep of a solid. The ball is round about the upright line
    // through its center, which the turn's axis runs beside, inside it:
    // every circle about the z axis lies in it whole or meets it in one
    // arc that the plane y = 0 halves. So what it passes through is the
    // ball where it starts and where it stops, and between them its
    // section by the half-plane y = 0, x ≥ 0 (a disc of radius 2 about
    // (1, 0) cut off by the axis), turned through the whole 120°.
    let root = 3.0_f64.sqrt();
    let ball = ball(s, [1.0, 0.0, 0.0], 2.0, ID)?;
    let mut swept = turned_through(
        [0.0, 0.0],
        [0.0, -root],
        &[
            (
                Piece::Arc {
                    center: [1.0, 0.0],
                    clockwise: false,
                },
                [0.0, root],
            ),
            (Piece::Line, [0.0, -root]),
        ],
        0.0,
        120.0,
    )?;
    for at in [0.0_f64, 120.0] {
        let turn = rotation_z(at.to_radians());
        swept = apply(Op::Union, &swept, &placed(&ball, &|p| turn * p)?)?;
    }
    Ok(swept)
}
