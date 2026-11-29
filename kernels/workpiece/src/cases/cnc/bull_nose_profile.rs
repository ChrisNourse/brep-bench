//! A plate with a groove milled round a six-lobed flower by a bull-nose mill, at three depths. The
//! second of the machining cases (`cnc/`): the path is all arcs, convex and concave, and the mill's
//! rounded corner sweeps tori round them.
use crate::misc::*;
use crate::prelude::*;
use crate::scene::Piece;
use workpiece_core::math::Point2;

/// The lap round the flower at the height `z`, from (102, 60) anticlockwise.
fn lap(z: f64) -> Result<workpiece_core::world::topo::Curve3, Grade> {
    let d = (2500.0 - 1200.0 * 3.0_f64.sqrt()).sqrt();
    let around = |r: f64, degrees: f64| {
        let a = degrees.to_radians();
        [60.0 + r * libm::cos(a), 60.0 + r * libm::sin(a)]
    };
    let lobe = |k: usize| around(30.0, 60.0 * k as f64);
    let valley = |k: usize| around(40.0, 60.0 * k as f64 + 30.0);
    // How far round a circle from the way to `a` to the way to `b`, the way `sign` says.
    let turn = |c: [f64; 2], from: [f64; 2], to: [f64; 2], sign: f64| {
        (sign * (heading(c, to) - heading(c, from))).rem_euclid(std::f64::consts::TAU) * sign
    };
    let mut path = Path::from(102.0, 60.0, z);
    let mut from = [102.0, 60.0];
    for k in 0..6 {
        let (l, v, next) = (lobe(k), valley(k), lobe((k + 1) % 6));
        // Each lobe anticlockwise to its valley, where the two touch (d apart, 12 and d − 12
        // across), and the valley clockwise to the next lobe.
        let touch = |a: [f64; 2], b: [f64; 2]| {
            let w = 12.0 / d;
            [a[0] + (b[0] - a[0]) * w, a[1] + (b[1] - a[1]) * w]
        };
        let (first, second) = (touch(l, v), touch(next, v));
        let (mut a, mut b) = (from, first);
        if k == 0 {
            a = [102.0, 60.0];
        }
        path.arc(l[0], l[1], turn(l, a, b, 1.0));
        (a, b) = (first, second);
        path.arc(v[0], v[1], turn(v, a, b, -1.0));
        from = second;
    }
    let l = lobe(0);
    path.arc(l[0], l[1], turn(l, from, [102.0, 60.0], 1.0));
    path.curve()
}

pub fn build(s: &mut Scene) -> Built {
    // The mill's section through its axis, square to its path, from its tip up: what it sweeps,
    // upright, along a path whose every turn is wider than it is.
    let p = Point2::new;
    let mut section = hand::Sided::default();
    section.line(p(-2.5, 0.0), p(2.5, 0.0));
    section.arc(p(2.5, 1.5), 1.5, p(0.0, -1.0), p(1.0, 0.0));
    section.line(p(4.0, 1.5), p(4.0, 25.0));
    section.line(p(4.0, 25.0), p(-4.0, 25.0));
    section.line(p(-4.0, 25.0), p(-4.0, 1.5));
    section.arc(p(-2.5, 1.5), 1.5, p(-1.0, 0.0), p(0.0, -1.0));
    let mut plate = block(s, [0.0, 0.0, -16.0], [120.0, 120.0, 0.0])?;
    // The plunges to each lap and the rise: the mill straight up and down at (102, 60) from its
    // deepest to its highest.
    let w = std::f64::consts::FRAC_1_SQRT_2;
    let mill = setup(s.outlined(
        [102.0, 60.0, -10.0],
        upright(),
        [0.0, 0.0],
        &[
            (Piece::Line, [2.5, 0.0]),
            (
                Piece::Spline {
                    between: vec![[4.0, 0.0]],
                    degree: 2,
                    knots: Vec::new(),
                    weights: vec![1.0, w, 1.0],
                },
                [4.0, 1.5],
            ),
            (Piece::Line, [4.0, 40.0]),
            (Piece::Line, [0.0, 40.0]),
            (Piece::Line, [0.0, 0.0]),
        ],
    ))?;
    plate = apply(Op::Cut, &plate, &mill)?;
    for z in [-4.0, -8.0, -10.0] {
        let groove = carried_round(&section, &lap(z)?, 120.0)?;
        plate = apply(Op::Cut, &plate, &groove)?;
    }
    Ok(plate)
}
