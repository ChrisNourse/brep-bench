//! A cone with its tip rounded: the cone on the z axis with its base, of radius 6, at z = 0 and its
//! apex at z = 12, so that its side leans in 1 for every 2 it rises, and the tip rounded by a ball
//! of radius 1 tangent to the side. The ball's center is on the axis at z = 12 − √5, and it touches
//! the side along the circle of radius 2/√5 at z = 12 − 4/√5; above that circle the solid's surface
//! is the ball, below it the cone. Shrink it by 1.5: the solid of every point at least 1.5 from the
//! solid's outside.
use crate::offsets::*;
use crate::prelude::*;
use crate::scene::Piece;

pub fn build(s: &mut Scene) -> Built {
    // Its half-section: the base, the side up to where the ball touches it, and the ball's arc
    // up to the axis.
    let root5 = 5f64.sqrt();
    let tip = Piece::Arc {
        center: [0.0, 12.0 - root5],
        clockwise: false,
    };
    let solid = setup(s.outlined(
        [0.0; 3],
        upright(),
        [0.0, 0.0],
        &[
            (Piece::Line, [6.0, 0.0]),
            (Piece::Line, [2.0 / root5, 12.0 - 4.0 / root5]),
            (tip, [0.0, 13.0 - root5]),
            (Piece::Line, [0.0, 0.0]),
        ],
    ))?;
    grown(&solid, -1.5)
}
