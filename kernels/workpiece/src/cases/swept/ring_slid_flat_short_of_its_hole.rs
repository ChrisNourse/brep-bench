//! The solid a ring fills as it slides across, square to its own axis, by less than the width of
//! its hole.
use crate::sweeps::*;
use crate::prelude::*;
use crate::scene::Piece;
use workpiece_core::world::topo::Curve3;
use workpiece_shape::arcs::ellipse;

const SLIDE: f64 = 6.0;

pub fn build(s: &mut Scene) -> Built {
    // No sweep of a solid. A line along x meets the ring in one stretch,
    // or in two either side of its hole; slid by 6, the two stretches'
    // sweeps run into one another unless the gap between them is wider
    // than 6, and the gap that is left is where the line is in the hole
    // both where the ring starts and where it stops. So the ring passes
    // through what it does with its hole filled, less what the hole at
    // its start and the hole at its end share. Filled, it is a convex
    // solid round about the z axis: every line along x that meets it
    // meets its section by the plane x = 0, a stadium, so what it passes
    // through is it where it starts and where it stops, and the stadium
    // slid along x.
    let arc = |center: [f64; 2]| Piece::Arc {
        center,
        clockwise: false,
    };
    let filled = setup(s.outlined(
        [0.0; 3],
        upright(),
        [0.0, -2.0],
        &[
            (Piece::Line, [6.0, -2.0]),
            (arc([6.0, 0.0]), [6.0, 2.0]),
            (Piece::Line, [0.0, 2.0]),
            (Piece::Line, [0.0, -2.0]),
        ],
    ))?;
    let half = |c: Point3, x: Point3, y: Point3| ellipse(c, x, y, std::f64::consts::PI);
    let stadium = vec![
        given(Curve3::line(
            Point3::new(0.0, -6.0, -2.0),
            Point3::new(0.0, 6.0, -2.0),
        ))?,
        half(Point3::Y * 6.0, Point3::Z * -2.0, Point3::Y * 2.0),
        given(Curve3::line(
            Point3::new(0.0, 6.0, 2.0),
            Point3::new(0.0, -6.0, 2.0),
        ))?,
        half(Point3::Y * -6.0, Point3::Z * 2.0, Point3::Y * -2.0),
    ];
    let by = Point3::X * SLIDE;
    let mut swept = slid("middle", &stadium, by)?;
    swept = apply(Op::Union, &swept, &filled)?;
    swept = apply(Op::Union, &swept, &placed(&filled, &|p| p + by)?)?;
    // Less what both holes share: the hole is everything within
    // 6 − √(4 − z²) of the axis between z = ±2, run on upright past them.
    let hole = setup(s.outlined(
        [0.0; 3],
        upright(),
        [0.0, -3.0],
        &[
            (Piece::Line, [6.0, -3.0]),
            (Piece::Line, [6.0, -2.0]),
            (
                Piece::Arc {
                    center: [6.0, 0.0],
                    clockwise: true,
                },
                [6.0, 2.0],
            ),
            (Piece::Line, [6.0, 3.0]),
            (Piece::Line, [0.0, 3.0]),
            (Piece::Line, [0.0, -3.0]),
        ],
    ))?;
    let lens = apply(Op::Intersect, &hole, &placed(&hole, &|p| p + by)?)?;
    apply(Op::Cut, &swept, &lens)
}
