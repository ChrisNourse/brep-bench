//! A curved block with a slot swung through it by a pin.
use crate::sweeps::*;
use crate::prelude::*;
use crate::scene::Piece;

pub fn build(s: &mut Scene) -> Built {
    // No sweep of a solid. Within √(11² + 0.5²) of the origin, a circle
    // about the z axis farther out than 11 meets the pin in two short
    // arcs, by its far end's rim; turned through 280° their sweeps run
    // into one another, so the pin sweeps what it does capped by that
    // sphere: everything with x ≥ 6 within 0.5 of the x axis and within
    // √121.25 of the origin. Every circle about the z axis meets that in
    // one arc that the plane y = 0 halves, so what it passes through is
    // it where it starts and where it stops (both clear of the block),
    // and between them its section by that plane turned through the
    // whole turn.
    let sector = ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?;
    let reach = 121.25_f64.sqrt();
    let pin = rod(s, 0, [0.0, 0.0], 6.0, 11.1, 0.5, 0.0)?;
    let capped = apply(Op::Intersect, &pin, &ball(s, [0.0; 3], reach, ID)?)?;
    let mut swept = turned_through(
        [0.0, 0.0],
        [6.0, -0.5],
        &[
            (Piece::Line, [11.0, -0.5]),
            (
                Piece::Arc {
                    center: [0.0, 0.0],
                    clockwise: false,
                },
                [11.0, 0.5],
            ),
            (Piece::Line, [6.0, 0.5]),
            (Piece::Line, [6.0, -0.5]),
        ],
        -140.0,
        280.0,
    )?;
    for at in [-140.0_f64, 140.0] {
        let turn = rotation_z(at.to_radians());
        swept = apply(Op::Union, &swept, &placed(&capped, &|p| turn * p)?)?;
    }
    apply(Op::Cut, &sector, &swept)
}
