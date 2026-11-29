//! A block, the box from (−10, −10, −10) to (40, 40, 0), with a groove cut into its top by a bull-
//! nose mill run along a path made of a line, an arc and a line.
use crate::sweeps::*;
use crate::prelude::*;
use crate::scene::Piece;
use workpiece_core::world::topo::Curve3;
use workpiece_shape::arcs::ellipse;
use workpiece_shape::swept::{Upright, along_path};

pub fn build(s: &mut Scene) -> Built {
    // No sweep of a solid. The mill is round about its upright axis, and
    // the path, in a level plane, turns wider than the mill: slid, every
    // line along the slide that meets the mill meets its section through
    // its axis square to the path; turned about (20, 10), every circle
    // about that line meets it in one arc that section halves. So what
    // the mill passes through is the mill where it starts and where it
    // stops, and that section swept along the path, turned with it.
    let block = block(s, [-10.0, -10.0, -10.0], [40.0, 40.0, 0.0])?;
    let arc = |center: [f64; 2]| Piece::Arc {
        center,
        clockwise: false,
    };
    let mill = setup(s.outlined(
        [0.0; 3],
        upright(),
        [0.0, -1.5],
        &[
            (Piece::Line, [1.5, -1.5]),
            (arc([1.5, -1.0]), [2.0, -1.0]),
            (Piece::Line, [2.0, 5.0]),
            (Piece::Line, [0.0, 5.0]),
            (Piece::Line, [0.0, -1.5]),
        ],
    ))?;
    // The section in the plane x = 0, across the first run.
    let p = |y: f64, z: f64| Point3::new(0.0, y, z);
    let quarter = |c: Point3, x: Point3, y: Point3| ellipse(c, x, y, FRAC_PI_2);
    let section = vec![
        given(Curve3::line(p(-1.5, -1.5), p(1.5, -1.5)))?,
        quarter(p(1.5, -1.0), Point3::Z * -0.5, Point3::Y * 0.5),
        given(Curve3::line(p(2.0, -1.0), p(2.0, 5.0)))?,
        given(Curve3::line(p(2.0, 5.0), p(-2.0, 5.0)))?,
        given(Curve3::line(p(-2.0, 5.0), p(-2.0, -1.0)))?,
        quarter(p(-1.5, -1.0), Point3::Y * -0.5, Point3::Z * -0.5),
    ];
    let path = [
        given(Curve3::line(Point3::ZERO, Point3::new(20.0, 0.0, 0.0)))?,
        quarter(
            Point3::new(20.0, 10.0, 0.0),
            Point3::Y * -10.0,
            Point3::X * 10.0,
        ),
        given(Curve3::line(
            Point3::new(30.0, 10.0, 0.0),
            Point3::new(30.0, 30.0, 0.0),
        ))?,
    ];
    let mut swept = kernel(along_path(
        "groove",
        &section,
        &path,
        false,
        Upright::Fixed(Point3::Z),
        0.0,
        1.0,
    ))?;
    swept = apply(Op::Union, &swept, &mill)?;
    swept = apply(
        Op::Union,
        &swept,
        &placed(&mill, &|p| p + Point3::new(30.0, 30.0, 0.0))?,
    )?;
    apply(Op::Cut, &block, &swept)
}
