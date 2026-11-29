//! A plate machined by a 2.5-axis program of three tools: a pocket round a round island, cleared at
//! three depths by raster passes and finished round its walls at each; a bore in the island's top;
//! and four holes drilled in the plate's corners. The third of the machining cases (`cnc/`), its
//! program nearly 400 moves, most of them in the air between cuts, as a real program's are.
use crate::misc::*;
use crate::prelude::*;
use workpiece_core::math::Point2;

/// What a flat end mill of `radius`, upright, its tip at the height `z`, sweeps as it runs straight
/// from (`a`, `y`) to (`b`, `y`): its round outline carried along the run, from its tip up `long`.
fn run(radius: f64, long: f64, a: f64, b: f64, y: f64, z: f64) -> Built {
    let p = Point2::new;
    let mut outline = hand::Sided::default();
    outline.line(p(a, y - radius), p(b, y - radius));
    outline.arc(p(b, y), radius, p(0.0, -1.0), p(1.0, 0.0));
    outline.arc(p(b, y), radius, p(1.0, 0.0), p(0.0, 1.0));
    outline.line(p(b, y + radius), p(a, y + radius));
    outline.arc(p(a, y), radius, p(0.0, 1.0), p(-1.0, 0.0));
    outline.arc(p(a, y), radius, p(-1.0, 0.0), p(0.0, -1.0));
    carried(
        &outline.sides,
        &|_| outline.points.clone(),
        Point3::new(0.0, 0.0, z),
        Point3::new(0.0, 0.0, z + long),
        Point3::Y,
        200.0,
    )
}

/// The section of a flat end mill of `radius`, `long` from its tip, through its axis and square
/// to its path.
fn section(radius: f64, long: f64) -> hand::Sided {
    let p = Point2::new;
    let mut s = hand::Sided::default();
    s.line(p(-radius, 0.0), p(radius, 0.0));
    s.line(p(radius, 0.0), p(radius, long));
    s.line(p(radius, long), p(-radius, long));
    s.line(p(-radius, long), p(-radius, 0.0));
    s
}

pub fn build(s: &mut Scene) -> Built {
    let mut cuts = Vec::new();
    // The pocket: at each depth the raster passes over D, the lap round the wall path and the lap
    // round the island path. (The plunges and rises at a pass's ends, and at a lap's start, are
    // within what the pass sweeps up to the plate's top, and above it.)
    for z in [-4.0, -8.0, -12.0] {
        for k in 0..15 {
            let y = 26.0 + 4.0 * f64::from(k);
            // The wall path's ends on the line: at its rounded corners below 32 and above 78.
            let corner = (32.0 - y).max(y - 78.0).max(0.0);
            let reach = 7.0 - (49.0 - corner * corner).sqrt();
            let (left, right) = (25.0 + reach, 135.0 - reach);
            if (y - 55.0).abs() < 20.0 {
                let half = (400.0 - (y - 55.0) * (y - 55.0)).sqrt();
                cuts.push(run(5.0, 30.0, left, 60.0 - half, y, z)?);
                cuts.push(run(5.0, 30.0, 60.0 + half, right, y, z)?);
            } else {
                cuts.push(run(5.0, 30.0, left, right, y, z)?);
            }
        }
        let mut wall = Path::from(80.0, 25.0, z);
        for (corner, (cx, cy)) in [
            ([135.0 - 7.0, 25.0], (128.0, 32.0)),
            ([135.0, 85.0 - 7.0], (128.0, 78.0)),
            ([25.0 + 7.0, 85.0], (32.0, 78.0)),
            ([25.0, 25.0 + 7.0], (32.0, 32.0)),
        ] {
            wall.line(corner[0], corner[1]);
            wall.arc(cx, cy, FRAC_PI_2);
        }
        wall.line(80.0, 25.0);
        cuts.push(carried_round(&section(5.0, 30.0), &wall.curve()?, 200.0)?);
        let mut island = Path::from(80.0, 55.0, z);
        island.arc(60.0, 55.0, -std::f64::consts::TAU);
        cuts.push(carried_round(&section(5.0, 30.0), &island.curve()?, 200.0)?);
    }
    // The bore: at each depth out from the middle, round, and back; the plunges and the rise.
    cuts.push(rod(s, 2, [60.0, 55.0], -6.0, 35.0, 3.0, 0.0)?);
    for z in [-3.0, -6.0] {
        cuts.push(run(3.0, 30.0, 60.0, 66.0, 55.0, z)?);
        let mut round = Path::from(66.0, 55.0, z);
        round.arc(60.0, 55.0, std::f64::consts::TAU);
        cuts.push(carried_round(&section(3.0, 30.0), &round.curve()?, 200.0)?);
    }
    // The holes: the drill pecking down to its tip at z = −14 and back up to z = 5, its point a
    // cone of 90° and its side 30 long from its tip.
    for (x, y) in [(8.0, 8.0), (152.0, 8.0), (152.0, 102.0), (8.0, 102.0)] {
        cuts.push(setup(s.turned(
            [x, y, -14.0],
            upright(),
            &[[0.0, 0.0], [4.0, 4.0], [4.0, 49.0], [0.0, 49.0]],
            None,
            None,
        ))?);
    }
    let mut plate = block(s, [0.0, 0.0, -20.0], [160.0, 110.0, 0.0])?;
    for cut in &cuts {
        plate = apply(Op::Cut, &plate, cut)?;
    }
    Ok(plate)
}
