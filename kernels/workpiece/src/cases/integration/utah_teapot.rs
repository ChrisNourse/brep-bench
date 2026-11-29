//! Martin Newell's teapot made a solid: the 32 bicubic Bézier patches of the usual data set
//! (Newell's 28 and the 4 of the bottom that Frank Crow added), in Newell's own coordinates, z up,
//! not the version squashed in z by Jim Blinn. The teapot rests on the origin, its spout toward +x
//! and its handle toward −x, and is symmetric about the plane y = 0.
use crate::misc::*;
use crate::prelude::*;
use std::sync::Arc;
use workpiece_core::world::topo::Curve3;
use workpiece_shape::fill::{Side, flat_over};
use workpiece_shape::{knitted, whole};

type Net = [[Point3; 4]; 4];

/// The patch over the net `net` (row i, column j), as one face.
fn patch(net: &Net) -> Built {
    let surface = bezier_patch((3, 3), &|i, j| net[i][j])?;
    done(whole(&Arc::new(surface), "patch"))
}

/// The cubic Bézier curve through `hull`.
fn cubic(hull: [Point3; 4]) -> Result<Side<'static>, Grade> {
    let curve = given(Curve3::new(3, bezier_knots(3), hull.to_vec(), None))?;
    Ok(Side {
        curve: Arc::new(curve),
        range: (0.0, 1.0),
        across: None,
        name: None,
    })
}

/// The flat face inside the loop of `sides`.
fn flat(sides: &[Side<'_>]) -> Built {
    done(flat_over(sides, "flat"))?
        .ok_or_else(|| Grade::Crashed("setup: a loop that is not flat".into()))
}

/// The four patches of a ring of the profile `profile`, its row `odd` (if any) given as it is.
fn ring(profile: [(f64, f64); 4], odd: Option<(usize, [Point3; 4])>) -> Vec<Net> {
    let mut first = [[Point3::ZERO; 4]; 4];
    for (i, (r, z)) in profile.into_iter().enumerate() {
        first[i] = [
            Point3::new(r, 0.0, z),
            Point3::new(r, -0.56 * r, z),
            Point3::new(0.56 * r, -r, z),
            Point3::new(0.0, -r, z),
        ];
    }
    if let Some((i, row)) = odd {
        first[i] = row;
    }
    (0..4)
        .map(|k| {
            let turn = rotation_z(-FRAC_PI_2 * k as f64);
            first.map(|row| row.map(|p| turn * p))
        })
        .collect()
}

/// A patch on y ≤ 0 and its mirror image in y = 0.
fn mirrored(net: Net) -> [Net; 2] {
    [net, net.map(|row| row.map(|p| Point3::new(p.x, -p.y, p.z)))]
}

/// The loop of row `i` of the nets.
fn loop_of(nets: &[Net], i: usize) -> Result<Vec<Side<'static>>, Grade> {
    nets.iter().map(|net| cubic(net[i])).collect()
}

/// The solid the patches `nets` bound with the flat faces inside the loops of rows `rows` of
/// those nets (each loop the nets given).
fn closed(nets: &[Net], ends: &[(Vec<Net>, usize)]) -> Built {
    let mut sheets = nets.iter().map(patch).collect::<Result<Vec<_>, _>>()?;
    for (of, i) in ends {
        sheets.push(flat(&loop_of(of, *i)?)?);
    }
    done(knitted(&sheets, "solid"))
}

pub fn build(_: &mut Scene) -> Built {
    let p = Point3::new;
    let rim = ring(
        [(1.4, 2.4), (1.3375, 2.53125), (1.4375, 2.53125), (1.5, 2.4)],
        None,
    );
    let upper = ring([(1.5, 2.4), (1.75, 1.875), (2.0, 1.35), (2.0, 0.9)], None);
    let lower = ring([(2.0, 0.9), (2.0, 0.45), (1.5, 0.225), (1.5, 0.15)], None);
    let bottom = ring([(1.5, 0.15), (1.5, 0.075), (1.425, 0.0), (0.0, 0.0)], None);
    let knob_row = [
        p(0.8, 0.0, 3.15),
        p(0.8, -0.45, 3.15),
        p(0.45, -0.8, 3.15),
        p(0.0, -0.8, 3.15),
    ];
    let knob = ring(
        [(0.0, 3.15), (0.8, 3.15), (0.0, 2.85), (0.2, 2.7)],
        Some((1, knob_row)),
    );
    let lid = ring([(0.2, 2.7), (0.4, 2.55), (1.3, 2.55), (1.3, 2.4)], None);
    let spout_lower = mirrored([
        [
            p(1.7, 0.0, 1.425),
            p(1.7, -0.66, 1.425),
            p(1.7, -0.66, 0.6),
            p(1.7, 0.0, 0.6),
        ],
        [
            p(2.6, 0.0, 1.425),
            p(2.6, -0.66, 1.425),
            p(3.1, -0.66, 0.825),
            p(3.1, 0.0, 0.825),
        ],
        [
            p(2.3, 0.0, 2.1),
            p(2.3, -0.25, 2.1),
            p(2.4, -0.25, 2.025),
            p(2.4, 0.0, 2.025),
        ],
        [
            p(2.7, 0.0, 2.4),
            p(2.7, -0.25, 2.4),
            p(3.3, -0.25, 2.4),
            p(3.3, 0.0, 2.4),
        ],
    ]);
    let spout_lip = mirrored([
        [
            p(2.7, 0.0, 2.4),
            p(2.7, -0.25, 2.4),
            p(3.3, -0.25, 2.4),
            p(3.3, 0.0, 2.4),
        ],
        [
            p(2.8, 0.0, 2.475),
            p(2.8, -0.25, 2.475),
            p(3.525, -0.25, 2.49375),
            p(3.525, 0.0, 2.49375),
        ],
        [
            p(2.9, 0.0, 2.475),
            p(2.9, -0.15, 2.475),
            p(3.45, -0.15, 2.5125),
            p(3.45, 0.0, 2.5125),
        ],
        [
            p(2.8, 0.0, 2.4),
            p(2.8, -0.15, 2.4),
            p(3.2, -0.15, 2.4),
            p(3.2, 0.0, 2.4),
        ],
    ]);
    let handle_upper = mirrored([
        [
            p(-1.6, 0.0, 2.025),
            p(-1.6, -0.3, 2.025),
            p(-1.5, -0.3, 2.25),
            p(-1.5, 0.0, 2.25),
        ],
        [
            p(-2.3, 0.0, 2.025),
            p(-2.3, -0.3, 2.025),
            p(-2.5, -0.3, 2.25),
            p(-2.5, 0.0, 2.25),
        ],
        [
            p(-2.7, 0.0, 2.025),
            p(-2.7, -0.3, 2.025),
            p(-3.0, -0.3, 2.25),
            p(-3.0, 0.0, 2.25),
        ],
        [
            p(-2.7, 0.0, 1.8),
            p(-2.7, -0.3, 1.8),
            p(-3.0, -0.3, 1.8),
            p(-3.0, 0.0, 1.8),
        ],
    ]);
    let handle_lower = mirrored([
        [
            p(-2.7, 0.0, 1.8),
            p(-2.7, -0.3, 1.8),
            p(-3.0, -0.3, 1.8),
            p(-3.0, 0.0, 1.8),
        ],
        [
            p(-2.7, 0.0, 1.575),
            p(-2.7, -0.3, 1.575),
            p(-3.0, -0.3, 1.35),
            p(-3.0, 0.0, 1.35),
        ],
        [
            p(-2.5, 0.0, 1.125),
            p(-2.5, -0.3, 1.125),
            p(-2.65, -0.3, 0.9375),
            p(-2.65, 0.0, 0.9375),
        ],
        [
            p(-2.0, 0.0, 0.9),
            p(-2.0, -0.3, 0.9),
            p(-1.9, -0.3, 0.6),
            p(-1.9, 0.0, 0.6),
        ],
    ]);
    let all = |parts: &[&[Net]]| parts.concat();
    let body = closed(&all(&[&rim, &upper, &lower, &bottom]), &[(rim.clone(), 0)])?;
    let lid = closed(&all(&[&knob, &lid]), &[(lid.clone(), 3)])?;
    let spout = closed(
        &all(&[&spout_lower, &spout_lip]),
        &[(spout_lower.to_vec(), 0), (spout_lip.to_vec(), 3)],
    )?;
    let handle = closed(
        &all(&[&handle_upper, &handle_lower]),
        &[(handle_upper.to_vec(), 0), (handle_lower.to_vec(), 3)],
    )?;
    let pot = apply(Op::Union, &body, &lid)?;
    let pot = apply(Op::Union, &pot, &spout)?;
    apply(Op::Union, &pot, &handle)
}
