//! The outside of a pipe elbow whose bend is tighter than the pipe is thick: a round tube of radius
//! r = 20 turned a quarter turn about a bend axis only R = 18 from its centre-line, with a straight
//! leg of length 40 at each end.
use crate::prelude::*;
use crate::scene::Piece;

pub fn build(s: &mut Scene) -> Built {
    // The disk turned all the way round the y axis: what of it lies
    // on the near side of the axis, (ρ − 18)² + y² ≤ 20², ρ ≥ 0, a
    // spindle torus (what lies past the axis turns inside that, and
    // inside the first leg over the quarter turn). The quarter turn is
    // the part of it where x ≥ 0 and z ≥ 0.
    let apex = (20.0_f64 * 20.0 - 18.0 * 18.0).sqrt();
    let spindle = setup(s.outlined(
        [0.0; 3],
        ID,
        [0.0, -apex],
        &[
            (
                Piece::Arc {
                    center: [18.0, 0.0],
                    clockwise: false,
                },
                [0.0, apex],
            ),
            (Piece::Line, [0.0, -apex]),
        ],
    ))?;
    let quadrant = block(s, [0.0, -30.0, 0.0], [50.0, 30.0, 50.0])?;
    let turn = apply(Op::Intersect, &spindle, &quadrant)?;
    let first = rod(s, 0, [0.0, 18.0], -40.0, 0.0, 20.0, 0.0)?;
    let second = rod(s, 2, [18.0, 0.0], -40.0, 0.0, 20.0, 0.0)?;
    apply(Op::Union, &apply(Op::Union, &turn, &first)?, &second)
}
