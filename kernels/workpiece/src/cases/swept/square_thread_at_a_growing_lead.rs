//! A rod, the cylinder of radius 5 about the z axis from z = 0 to z = 20, threaded by a bar carried
//! along a path whose lead grows as it climbs, as a variable-pitch screw is cut.
use crate::sweeps::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    // No sweep of a solid. What a solid passes through as it moves is it
    // where it starts and what its faces sweep where they lead (where the
    // motion moves them outward). Turning and rising, the bar moves a
    // point p at ẑ × p + ẑ·(its rise's rate) a radian, the rate always
    // more than nothing: so its tip leads where y ≥ 0 and its top all
    // over, whatever the lead. Only the bar's part within 6 of the axis
    // reaches the rod, and what the motion carries there stays there, so
    // take the bar as far as x = 6 and |y| = 6 (its faces there stay 6 or
    // more from the axis). It starts clear of the rod.
    let rod = rod(s, 2, [0.0, 0.0], 0.0, 20.0, 5.0, 0.0)?;
    let rise = |degrees: f64| {
        let t = degrees / 360.0;
        6.0 * t + 0.3 * t * t
    };
    // The bar where it has not turned, lowered to where its rise starts.
    let p = |x: f64, y: f64, z: f64| Point3::new(x, y, z);
    let tip = [
        p(4.0, 0.0, -1.0),
        p(4.0, 6.0, -1.0),
        p(4.0, 6.0, 1.0),
        p(4.0, 0.0, 1.0),
    ];
    let top = [
        p(4.0, -6.0, 1.0),
        p(6.0, -6.0, 1.0),
        p(6.0, 6.0, 1.0),
        p(4.0, 6.0, 1.0),
    ];
    let (from, to) = (-90.0, 1260.0);
    let low = |q: [Point3; 4]| q.map(|c| c + Point3::Z * rise(from));
    let mut swept = turned_rising("tip", &low(tip), from, to, &rise)?;
    swept = apply(
        Op::Union,
        &swept,
        &turned_rising("top", &low(top), from, to, &rise)?,
    )?;
    apply(Op::Cut, &rod, &swept)
}
