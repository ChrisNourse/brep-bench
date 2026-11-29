//! A prism from z = 0 to z = 6 on a closed spline, the periodic uniform cubic B-spline on the eight
//! control points (−10, −5), (0, −7), (10, −5), (12, 4), (4, 7), (0, 3), (−4, 7), (−12, 4) — a bean
//! dented at the top — the spline where the prism's side meets its top rounded to radius 1: the
//! pipe a ball of radius 1 sweeps rolling round the inside of the rim touching the top and the
//! side, convex round the bean's ends and saddle-shaped through the dent.
//!
//! The side is lofted as one closed cubic B-spline sheet, the spline carried straight up, and the
//! rim rounded half by half: a sheet has no period (`Surface::periods`), so a loop all round it is
//! refused ("loop 0 turns the wrong way"), and a run on part of the sheet, going on tangent into
//! the rest, is cut off at its section where the Boolean is refused. So the bean is halved by the
//! plane x = 0 it is symmetric about, square to the rim where it crosses, each half's rim rolled
//! and taken off, and the halves united again.
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{kept, lofted};
use cad_kernel::fillet::roll;
use cad_kernel::geom::{tolerance_over, V};
use cad_kernel::nurbs::Net;
use cad_kernel::topo::Brep;

const POLES: [[f64; 2]; 8] = [
    [-10., -5.], [0., -7.], [10., -5.], [12., 4.], [4., 7.], [0., 3.], [-4., 7.], [-12., 4.],
];
const HEIGHT: f64 = 6.;
const ROUND: f64 = 1.;
/// What each round's canal is fitted within (mm): at the part's own tolerance (2.4e-8 mm, the bar
/// 2.4e-6 mm) the densest net misses the saddle through the dent by 2.8e-6 mm, and the ball's
/// traced centre is read not to lie between its run's ends.
const FIT: f64 = 1e-5;

/// The prism on the spline, lofted up z on one closed sheet: the periodic spline as a B-spline on
/// eleven poles (the eight counted round from `first`, the first three again after them) over the
/// knots 0, 1, …, 14, carried straight up. Its seam stands where the segment on the poles `first`
/// to `first` + 3 starts.
fn prism(first: usize) -> Result<Brep, String> {
    let side = Net {
        du: 3,
        dv: 1,
        uknots: (0..15).map(f64::from).collect(),
        vknots: vec![0., 0., 1., 1.],
        poles: (0..11).map(|k| POLES[(first + k) % 8])
            .map(|[x, y]| vec![[x, y, 0.], [x, y, HEIGHT]]).collect(),
        weights: None,
    };
    lofted([0., 0., 0.], [0., 0., 1.], [0., HEIGHT], vec![vec![side]])
}

/// The point the spline's segment on the poles `i` to `i` + 3 starts at, on the rim.
fn on_rim(i: usize) -> [f64; 3] {
    let [a, b, c] = [0, 1, 2].map(|k| POLES[(i + k) % 8]);
    [(a[0] + 4. * b[0] + c[0]) / 6., (a[1] + 4. * b[1] + c[1]) / 6., HEIGHT]
}

/// The tolerance (mm) the Booleans with a rolled round are made to at least: at the part's own
/// (1e-8 mm) the search for where the round's end arc, cut off at the halves' flat, touches the
/// sheet it is tangent to reads more boxes than any search may.
const FLOOR: f64 = 1e-5;

/// The part `part(s)` builds, its edge through `at(s)` rounded to `r` in the half of it on the
/// side `s` `across` ≥ 0 of the plane through the origin square to `across`, for both halves,
/// united: each half's run ends on that plane's flat, where its ball's section is cut off, the
/// round taken off a convex edge and filled in at a concave one. Each round's canal is fitted
/// within `fit` (mm) at least, the half's own tolerance where that is more.
fn rounded_by_halves(part: &dyn Fn(f64) -> Result<Brep, String>, across: V,
                      at: &dyn Fn(f64) -> V, r: f64, fit: f64) -> Result<Brep, String> {
    let mut whole: Option<Brep> = None;
    for s in [1., -1.] {
        let half = kept(&part(s)?, [0., 0., 0.], across.map(|x| s * x), 0.)?;
        let round = roll(&half, at(s), r, tolerance_over(half.size(), fit))?;
        let op = if round.concave { Op::Union } else { Op::Cut };
        let half = combined(&half, &round.piece, op, FLOOR)?;
        whole = Some(match whole {
            None => half,
            Some(w) => combined(&w, &half, Op::Union, FLOOR)?,
        });
    }
    Ok(whole.expect("two halves"))
}

pub fn build() -> Result<Brep, String> {
    // the half x ≥ 0 on the sheet seamed at the far end of the other, (−10.33, 3), its rim picked
    // at (8.67, −3.83); the half x ≤ 0 likewise mirrored
    let part = |s: f64| prism(if s > 0. { 6 } else { 2 });
    rounded_by_halves(&part, [1., 0., 0.], &|s| on_rim(if s > 0. { 1 } else { 7 }), ROUND, FIT)
}
