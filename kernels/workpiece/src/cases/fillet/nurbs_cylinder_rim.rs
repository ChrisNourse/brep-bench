//! A cylinder of radius 5 on the z axis, from z = 0 to z = 10, whose side is one rational B-spline
//! surface (a NURBS) and whose ends are flat disks on the planes z = 0 and z = 10.
use crate::blends::*;
use crate::prelude::*;
use std::f64::consts::FRAC_1_SQRT_2 as W;
use std::sync::Arc;
use workpiece_core::world::topo::NurbsSurface;
use workpiece_shape::fill::{Side, flat_over};
use workpiece_shape::{knitted, whole};

pub fn build(_: &mut Scene) -> Built {
    // Around the axis (u): the circle of radius 5, nine control points; up it (v): z = 0 to 10.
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
    let (mut points, mut weights) = (Vec::new(), Vec::new());
    for ((cx, cy), w) in circle.into_iter().zip(circle_w) {
        points.extend([
            Point3::new(5.0 * cx, 5.0 * cy, 0.0),
            Point3::new(5.0 * cx, 5.0 * cy, 10.0),
        ]);
        weights.extend([w, w]);
    }
    let surface = NurbsSurface::new(
        2,
        1,
        vec![
            0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
        ],
        vec![0.0, 0.0, 1.0, 1.0],
        9,
        2,
        points,
        Some(weights),
    )
    .map_err(|e| Grade::Crashed(format!("setup: {e}")))?;
    // The side as one face, closed on its seam: its two free edges are the end circles, and a
    // disk over each closes it.
    let side = done(whole(&Arc::new(surface), "side"))?;
    let mut sheets = vec![side.clone()];
    for z in [0.0, 10.0] {
        let rim = side
            .edges
            .iter()
            .find(|e| e.ends[0] == e.ends[1] && near(e.curve.point_at(e.range.0).z, z))
            .ok_or_else(|| Grade::Crashed("setup: the side has no end circle".into()))?;
        let end = Side {
            curve: rim.curve.clone(),
            range: rim.range,
            across: None,
            name: None,
        };
        sheets.push(
            done(flat_over(&[end], "end"))?
                .ok_or_else(|| Grade::Refused("the end circle is not flat".into()))?,
        );
    }
    let post = done(knitted(&sheets, "post"))?;
    let rim = pick(&post, |_, m, _| near(m.z, 10.0) && near(rho(m), 5.0));
    blended(&post, &rim, &round(1.0), true)
}
