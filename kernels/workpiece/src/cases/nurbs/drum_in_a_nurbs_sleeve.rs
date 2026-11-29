//! A drum and a sleeve around it, united. The sleeve's bore is the drum's own cylinder, but written
//! as a NURBS surface, so the union must recognise a B-spline face lying exactly on a cylinder.
use crate::misc::*;
use crate::prelude::*;
use std::f64::consts::FRAC_1_SQRT_2 as W;
use std::sync::Arc;
use workpiece_core::world::topo::{Curve3, NurbsSurface};
use workpiece_shape::fill::{Side, flat_over};

pub fn build(s: &mut Scene) -> Built {
    let around = [
        (0.0, 5.0),
        (-5.0, 5.0),
        (-5.0, 0.0),
        (-5.0, -5.0),
        (0.0, -5.0),
        (5.0, -5.0),
        (5.0, 0.0),
        (5.0, 5.0),
        (0.0, 5.0),
    ];
    let weights = [1.0, W, 1.0, W, 1.0, W, 1.0, W, 1.0];
    let knots = vec![
        0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
    ];
    let ring = |z: f64| around.iter().map(move |(x, y)| Point3::new(*x, *y, z));
    // The bore, as the case gives it, and the circles it ends in.
    let points = ring(2.0).zip(ring(8.0)).flat_map(|(a, b)| [a, b]).collect();
    let all = weights.iter().flat_map(|w| [*w, *w]).collect();
    let bore = given(NurbsSurface::new(
        2,
        1,
        knots.clone(),
        bezier_knots(1),
        9,
        2,
        points,
        Some(all),
    ))?;
    let bore = done(workpiece_shape::whole(&Arc::new(bore), "bore"))?;
    let mut sheets = vec![bore];
    for z in [2.0, 8.0] {
        let rim = given(Curve3::new(
            2,
            knots.clone(),
            ring(z).collect(),
            Some(weights.to_vec()),
        ))?;
        let side = Side {
            curve: Arc::new(rim),
            range: (0.0, 1.0),
            across: None,
            name: None,
        };
        let cap = done(flat_over(&[side], "cap"))?;
        sheets.push(cap.ok_or_else(|| Grade::Crashed("setup: the bore's rim is flat".into()))?);
    }
    // What the bore holds; the sleeve is the cylinder of radius 7 less that.
    let core = done(workpiece_shape::knitted(&sheets, "core"))?;
    let outer = rod(s, 2, [0.0, 0.0], 2.0, 8.0, 7.0, 0.0)?;
    let sleeve = apply(Op::Cut, &outer, &core)?;
    let drum = rod(s, 2, [0.0, 0.0], 0.0, 10.0, 5.0, 0.0)?;
    apply(Op::Union, &drum, &sleeve)
}
