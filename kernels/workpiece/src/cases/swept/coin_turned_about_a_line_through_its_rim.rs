//! The solid a thick disc fills as it is turned partway about an upright line that passes through
//! its rim.
use crate::sweeps::*;
use crate::prelude::*;
use crate::scene::Piece;
use workpiece_shape::arcs::ellipse;

pub fn build(s: &mut Scene) -> Built {
    // No sweep of a solid. Every circle about the z axis that meets the
    // disc meets it in one arc: one that starts on its face y = 0 (the
    // circles that pass through that face) or ends on its face y = 0.5
    // (those farther out, which pass by its rim). So what the disc passes
    // through turning by 90° is the disc where it starts and where it
    // stops, and what those two faces sweep: the face y = 0, in a plane
    // through the axis, turned (a revolve), and the face y = 0.5 swept
    // along the arc a point of it runs along.
    let coin = rod(s, 1, [2.0, 0.0], 0.0, 0.5, 2.0, 0.0)?;
    let arc = |center: [f64; 2]| Piece::Arc {
        center,
        clockwise: false,
    };
    let near = turned_through(
        [0.0, 0.0],
        [0.0, 0.0],
        &[(arc([2.0, 0.0]), [4.0, 0.0]), (arc([2.0, 0.0]), [0.0, 0.0])],
        0.0,
        90.0,
    )?;
    let rim = ellipse(
        Point3::new(2.0, 0.5, 0.0),
        Point3::X * 2.0,
        Point3::Z * 2.0,
        std::f64::consts::TAU,
    );
    let far = screwed_outline("far", &[rim], 0.0, 0.0, 90.0)?;
    let mut all = far;
    for at in [0.0_f64, 90.0] {
        let turn = rotation_z(at.to_radians());
        all = apply(Op::Union, &all, &placed(&coin, &|p| turn * p)?)?;
    }
    apply(Op::Union, &all, &near)
}
