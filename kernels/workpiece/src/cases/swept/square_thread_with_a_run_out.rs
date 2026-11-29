//! A rod, the cylinder of radius 5 about the z axis from z = 0 to z = 20, with a thread cut partway
//! up it by a bar that is then withdrawn straight out of its groove, as a lathe's tool runs out of
//! a thread. The tool's path is made of two pieces.
use crate::sweeps::*;
use crate::prelude::*;

/// The bar's tip, half its width along the axis, and half its width across it (within 6 of the
/// axis).
const TIP: f64 = 4.0;
const HALF: f64 = 1.0;
const WIDE: f64 = 6.0;
/// The screw's lead, and the turns it runs from and to, in degrees.
const LEAD: f64 = 6.0;
const FROM: f64 = -90.0;
const TO: f64 = 900.0;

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
    // Then it slides back along its own length, through nothing but where
    // it already was and beyond, clear of the rod (its tip ends at x = −7).
    apply(Op::Cut, &rod, &swept)
}
