//! A solid cone standing on the disk of radius 5 about the z axis in the plane z = 0, its apex at
//! (0, 0, 10), whose side is one rational B-spline surface (a NURBS) with a pole at the apex,
//! closed by a flat disk at its base.
use crate::prelude::*;
use std::f64::consts::FRAC_1_SQRT_2 as W;
use std::sync::Arc;
use workpiece_core::world::topo::NurbsSurface;
use workpiece_shape::fill::{Side, flat_over};
use workpiece_shape::{knitted, whole};

pub fn build(_: &mut Scene) -> Built {
    // Around the axis (u): the base circle of radius 5, nine control points; up it (v): to nine
    // copies of the apex, with the same weights.
    let circle = [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (-1.0, 1.0), (-1.0, 0.0), (-1.0, -1.0), (0.0, -1.0), (1.0, -1.0), (1.0, 0.0)];
    let circle_w = [1.0, W, 1.0, W, 1.0, W, 1.0, W, 1.0];
    let apex = Point3::new(0.0, 0.0, 10.0);
    let (mut points, mut weights) = (Vec::new(), Vec::new());
    for ((cx, cy), w) in circle.into_iter().zip(circle_w) {
        points.extend([Point3::new(5.0 * cx, 5.0 * cy, 0.0), apex]);
        weights.extend([w, w]);
    }
    let surface = NurbsSurface::new(
        2,
        1,
        vec![0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0],
        vec![0.0, 0.0, 1.0, 1.0],
        9,
        2,
        points,
        Some(weights),
    )
    .map_err(|e| Grade::Crashed(format!("setup: {e}")))?;
    // The side as one face, closed on its seam and at its apex: its one free edge is the base
    // circle, and the disk over that closes it.
    let side = done(whole(&Arc::new(surface), "side"))?;
    let rim = side.edges.iter().find(|e| e.ends[0] == e.ends[1] && e.curve.point_at(e.range.0).z.abs() < 1e-9);
    let rim = rim.ok_or_else(|| Grade::Crashed("setup: the side has no base circle".into()))?;
    let base = Side { curve: rim.curve.clone(), range: rim.range, across: None, name: None };
    let disk = done(flat_over(&[base], "base"))?
        .ok_or_else(|| Grade::Refused("the base circle is not flat".into()))?;
    done(knitted(&[side, disk], "cone"))
}
