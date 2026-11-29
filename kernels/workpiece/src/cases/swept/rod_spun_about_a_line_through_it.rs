//! The solid a rod fills as it is spun partway about an upright line that passes through it.
use crate::sweeps::*;
use crate::prelude::*;
use crate::scene::Piece;

pub fn build(s: &mut Scene) -> Built {
    // No sweep of a solid. A circle about the z axis meets the rod's two
    // arms (x ≥ 0 and x ≤ 0) apart, half a turn apart, and what the rod
    // passes through is what each arm does. A circle farther out than an
    // arm's end meets it in two short arcs, by its rim; turned through
    // 120° their sweeps run into one another, so each arm sweeps what it
    // does capped by the sphere about the origin through its end's rim.
    // Every circle about the axis meets a capped arm in one arc that its
    // half-plane through the axis halves, so what it passes through is
    // it where it starts and where it stops, and between them its
    // section by that half-plane turned through the whole turn.
    let (right, left) = (25.25_f64.sqrt(), 9.25_f64.sqrt());
    let long = rod(s, 0, [0.0, 0.0], -3.1, 5.1, 0.5, 0.0)?;
    let far = apply(Op::Intersect, &long, &ball(s, [0.0; 3], right, ID)?)?;
    let near = apply(
        Op::Union,
        &ball(s, [0.0; 3], left, ID)?,
        &block(s, [-2.5, -1.0, -1.0], [6.0, 1.0, 1.0])?,
    )?;
    let capped = apply(Op::Intersect, &far, &near)?;
    let fan = |end: f64, from: f64| {
        turned_through(
            [0.0, 0.0],
            [0.0, -0.5],
            &[
                (Piece::Line, [end, -0.5]),
                (
                    Piece::Arc {
                        center: [0.0, 0.0],
                        clockwise: false,
                    },
                    [end, 0.5],
                ),
                (Piece::Line, [0.0, 0.5]),
                (Piece::Line, [0.0, -0.5]),
            ],
            from,
            120.0,
        )
    };
    let mut swept = apply(Op::Union, &fan(5.0, 0.0)?, &fan(3.0, 180.0)?)?;
    for at in [0.0_f64, 120.0] {
        let turn = rotation_z(at.to_radians());
        swept = apply(Op::Union, &swept, &placed(&capped, &|p| turn * p)?)?;
    }
    Ok(swept)
}
