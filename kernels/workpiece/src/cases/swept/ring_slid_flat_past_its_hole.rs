//! The solid a ring fills as it slides across, square to its own axis, farther than the width of
//! its hole.
use crate::sweeps::*;
use crate::prelude::*;
use crate::scene::Piece;
use workpiece_core::world::topo::Curve3;
use workpiece_shape::arcs::ellipse;

const SLIDE: f64 = 15.0;

pub fn build(s: &mut Scene) -> Built {
    // No sweep of a solid. A line along x meets the ring in one stretch, or in two either side
    // of its hole, at most 8 apart; slid by more than that, the two
    // stretches' sweeps run into one another, and the ring passes through
    // what it does with its hole filled: a convex solid round about the
    // z axis. Every line along x that meets that meets its section by the
    // plane x = 0, a stadium, so what it passes through is it where it
    // starts and where it stops, and the stadium slid along x.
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
    Ok(swept)
}
