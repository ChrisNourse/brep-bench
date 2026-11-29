//! A plate, the box from (−10, −10, 0) to (10, 10, 4), with an annular cut made right through it by
//! a core drill pushed along its own leaning axis.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::arcs::ellipse;
use workpiece_shape::swept::{Upright, area_along_path};

pub fn build(s: &mut Scene) -> Built {
    // No sweep of a solid. Slid along its own axis, the tube passes
    // through the tube that runs from where its far end starts to where
    // it stops: its annular section slid along the axis, from 18 before
    // (0, 0, 2) to 18 past it.
    let plate = block(s, [-10.0, -10.0, 0.0], [10.0, 10.0, 4.0])?;
    let (sin, cos) = 30.0_f64.to_radians().sin_cos();
    let u = Point3::new(sin, 0.0, cos);
    let start = Point3::new(0.0, 0.0, 2.0) - u * 18.0;
    let circle = |r: f64| {
        vec![ellipse(
            start,
            Point3::Y * r,
            u.cross(Point3::Y) * r,
            std::f64::consts::TAU,
        )]
    };
    let path = [given(workpiece_core::world::topo::Curve3::line(
        start,
        start + u * 36.0,
    ))?];
    let tube = kernel(area_along_path(
        "tube",
        &[(circle(2.5), false), (circle(1.5), true)],
        &path,
        false,
        Upright::Fixed(Point3::X),
        0.0,
        1.0,
    ))?;
    apply(Op::Cut, &plate, &tube)
}
