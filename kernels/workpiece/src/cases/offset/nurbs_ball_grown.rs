//! A ball of radius 5 centered on the origin, its whole surface one rational B-spline surface (a
//! NURBS), the standard biquadratic sphere of `geometry/nurbs-sphere`: a 9 × 5 net whose first and
//! last rows each collapse to a single point, a pole.
use crate::offsets::*;
use crate::prelude::*;
use std::f64::consts::FRAC_1_SQRT_2 as W;
use std::sync::Arc;
use workpiece_core::world::topo::NurbsSurface;
use workpiece_shape::{knitted, whole};

pub fn build(_: &mut Scene) -> Built {
    // Around the axis (u): the unit circle, nine control points; along the meridian (v): the
    // semicircle (ρ, z) from the south pole to the north, five.
    let circle = [
        (1.0, 0.0),
        (1.0, 1.0),
        (0.0, 1.0),
        (-1.0, 1.0),
        (-1.0, 0.0),
        (-1.0, -1.0),
        (0.0, -1.0),
        (1.0, -1.0),
        (1.0, 0.0),
    ];
    let circle_w = [1.0, W, 1.0, W, 1.0, W, 1.0, W, 1.0];
    let meridian = [(0.0, -5.0), (5.0, -5.0), (5.0, 0.0), (5.0, 5.0), (0.0, 5.0)];
    let meridian_w = [1.0, W, 1.0, W, 1.0];
    let (mut points, mut weights) = (Vec::new(), Vec::new());
    for (i, (cx, cy)) in circle.into_iter().enumerate() {
        for (j, (rho, z)) in meridian.into_iter().enumerate() {
            points.push(Point3::new(rho * cx, rho * cy, z));
            weights.push(circle_w[i] * meridian_w[j]);
        }
    }
    let surface = NurbsSurface::new(
        2,
        2,
        vec![
            0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
        ],
        vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0],
        9,
        5,
        points,
        Some(weights),
    )
    .map_err(|e| Grade::Crashed(format!("setup: {e}")))?;
    // The whole surface as one face: closed on its seam, and at its two poles.
    let face = done(whole(&Arc::new(surface), "ball"))?;
    grown(&done(knitted(&[face], "ball"))?, 2.0)
}
