//! A curved block, cut by the inner side of a bar turned past it about the block's own axis.
use crate::sweeps::*;
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    // No sweep of a solid. The bar is symmetric in the plane y = 0, so
    // its section there, turned through the whole turn, is within what it
    // passes through. Within the block's heights the point of the bar
    // nearest the z axis at each height is on its inner side in that
    // plane, 10 + z·tan 20° out, and the section runs from there to past
    // the block's outer wall: so within the block, and its angles (inside
    // the turn's, the bar clear of it at both ends), what the bar passes
    // through is that section turned.
    let sector = ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?;
    let (sin, cos) = 20.0_f64.to_radians().sin_cos();
    // Along the bar's length, and out from its inner side.
    let (along, out) = ([sin, cos], [cos, -sin]);
    let at = |l: f64, o: f64| [10.0 + along[0] * l + out[0] * o, along[1] * l + out[1] * o];
    let swept = turned_through(
        [0.0, 0.0],
        at(-3.0, 0.0),
        &[
            (crate::scene::Piece::Line, at(-3.0, 3.0)),
            (crate::scene::Piece::Line, at(3.0, 3.0)),
            (crate::scene::Piece::Line, at(3.0, 0.0)),
            (crate::scene::Piece::Line, at(-3.0, 0.0)),
        ],
        -140.0,
        280.0,
    )?;
    apply(Op::Cut, &sector, &swept)
}
