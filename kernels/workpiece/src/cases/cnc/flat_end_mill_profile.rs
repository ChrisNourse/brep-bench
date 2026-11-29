//! A plate with a groove milled round a cross, as a CNC program cuts it: a flat end mill taken
//! round the cross's outline at three depths, each lap a little deeper than the last. The first and
//! easiest of the machining cases (`cnc/`), which grow to a five-axis program of hundreds of
//! passes; each takes the plate less **everything its cutters pass through**.
use crate::misc::*;
use crate::prelude::*;
use workpiece_core::math::Point2;

/// The lap round the rounded cross at the height `z`, from (60, 10) along +x.
fn lap(z: f64) -> Result<workpiece_core::world::topo::Curve3, Grade> {
    let corners = [
        [45.0, 10.0],
        [75.0, 10.0],
        [75.0, 30.0],
        [100.0, 30.0],
        [100.0, 60.0],
        [75.0, 60.0],
        [75.0, 80.0],
        [45.0, 80.0],
        [45.0, 60.0],
        [20.0, 60.0],
        [20.0, 30.0],
        [45.0, 30.0],
    ];
    let mut path = Path::from(60.0, 10.0, z);
    for k in 1..=12 {
        let (before, at, after) = (corners[k - 1], corners[k % 12], corners[(k + 1) % 12]);
        let (a, b) = (heading(before, at), heading(at, after));
        let (din, dout) = ([libm::cos(a), libm::sin(a)], [libm::cos(b), libm::sin(b)]);
        // The quarter circle of radius 6 tangent to both sides.
        path.line(at[0] - 6.0 * din[0], at[1] - 6.0 * din[1]);
        let turn = (b - a + 3.0 * std::f64::consts::PI).rem_euclid(std::f64::consts::TAU)
            - std::f64::consts::PI;
        path.arc(
            at[0] - 6.0 * din[0] + 6.0 * dout[0],
            at[1] - 6.0 * din[1] + 6.0 * dout[1],
            turn,
        );
    }
    path.line(60.0, 10.0);
    path.curve()
}

pub fn build(s: &mut Scene) -> Built {
    // The mill's section square to its path, from its tip up: what it sweeps, upright, along a
    // path whose every turn is wider than it is.
    let mut section = hand::Sided::default();
    let p = Point2::new;
    section.line(p(-3.0, 0.0), p(3.0, 0.0));
    section.line(p(3.0, 0.0), p(3.0, 20.0));
    section.line(p(3.0, 20.0), p(-3.0, 20.0));
    section.line(p(-3.0, 20.0), p(-3.0, 0.0));
    let mut plate = block(s, [0.0, 0.0, -15.0], [120.0, 90.0, 0.0])?;
    // The plunge to the first lap, the three laps (each plunging on from the last) and the rise
    // back up: the mill straight up and down at (60, 10) from its deepest to its highest.
    let upright = rod(s, 2, [60.0, 10.0], -9.0, 25.0, 3.0, 0.0)?;
    plate = apply(Op::Cut, &plate, &upright)?;
    for z in [-3.0, -6.0, -9.0] {
        let groove = carried_round(&section, &lap(z)?, 120.0)?;
        plate = apply(Op::Cut, &plate, &groove)?;
    }
    Ok(plate)
}
