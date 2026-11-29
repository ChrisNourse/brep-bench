//! A rod, the cylinder of radius 5 about the z axis from z = 0 to z = 20, threaded by a bar carried
//! along a screw so fine that the turns of the groove meet: the rod's own surface is cut away
//! everywhere, and what is left between neighbouring turns is a thread whose crest is a sharp
//! helical edge.
use crate::sweeps::*;
use crate::prelude::*;

/// The bar's tip, half its width along the axis, and half its width across it (within 6 of the
/// axis).
const TIP: f64 = 4.5;
const HALF: f64 = 0.45;
const WIDE: f64 = 6.0;
/// The screw's lead, and the turns it runs from and to, in degrees.
const LEAD: f64 = 1.0;
const FROM: f64 = -180.0;
const TO: f64 = 7380.0;

pub fn build(s: &mut Scene) -> Built {
    // No sweep of a solid. What a solid carried along a screw passes
    // through is it where it starts and what its faces sweep where they
    // lead (where the screw moves them outward). Only the bar's part
    // within 6 of the axis reaches the rod, and what the screw carries
    // there stays there, so take the bar as far as x = 6 and |y| = 6
    // (its faces there stay 6 or more from the axis). Its tip leads where
    // y ≥ 0, its top all over; it starts clear of the rod.
    let rod = rod(s, 2, [0.0, 0.0], 0.0, 20.0, 5.0, 0.0)?;
    let p = Point3::new;
    let tip = [
        p(TIP, 0.0, -HALF),
        p(TIP, WIDE, -HALF),
        p(TIP, WIDE, HALF),
        p(TIP, 0.0, HALF),
    ];
    let top = [
        p(TIP, -WIDE, HALF),
        p(6.0, -WIDE, HALF),
        p(6.0, WIDE, HALF),
        p(TIP, WIDE, HALF),
    ];
    let mut swept = screwed("tip", &tip, LEAD, FROM, TO)?;
    swept = apply(Op::Union, &swept, &screwed("top", &top, LEAD, FROM, TO)?)?;
    apply(Op::Cut, &rod, &swept)
}
