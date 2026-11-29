//! A rod, the cylinder of radius 5 about the z axis from z = 0 to z = 20, threaded by a drafted bar
//! whose section is a slot, carried along a screw.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_core::math::Point2;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let rod = rod(s, 2, [0.0, 0.0], 0.0, 20.0, 5.0, 0.0)?;
    // The bar: the slot in the plane x = 12 carried along −x to x = 4, shrinking by s·tan 3° on
    // every side at x = 12 − s (its half discs about the same centers), so its sides are planes
    // and half cones. In the section, its x across the bar (along y) and its y up (along z).
    let shrink = 8.0 * 3f64.to_radians().tan();
    let sides = slot(1.0).sides;
    let at = |share: f64| slot(1.0 - shrink * share).points;
    let bar = carried(
        &sides,
        &at,
        Point3::new(12.0, 0.0, 0.0),
        Point3::new(4.0, 0.0, 0.0),
        Point3::Z,
        30.0,
    )?;
    // Right-handed about the z axis, rising 6 a turn, from a turn of −90° to one of 1350°.
    let screw = Motion::Screw {
        origin: Point3::ZERO,
        axis: Point3::Z,
        from: (-90f64).to_radians(),
        to: 1350f64.to_radians(),
        rise: 6.0 / std::f64::consts::TAU,
    };
    let groove = kernel(passed(&bar, &screw, "groove"))?;
    apply(Op::Cut, &rod, &groove)
}

/// The slot of half discs of radius `r` about (±1.5, 0) and the straight sides between them.
fn slot(r: f64) -> hand::Sided {
    let mut outline = hand::Sided::default();
    let (right, left) = (Point2::new(1.5, 0.0), Point2::new(-1.5, 0.0));
    outline.line(left + Point2::new(0.0, -r), right + Point2::new(0.0, -r));
    outline.arc(right, r, -Point2::Y, Point2::X);
    outline.arc(right, r, Point2::X, Point2::Y);
    outline.line(right + Point2::new(0.0, r), left + Point2::new(0.0, r));
    outline.arc(left, r, Point2::Y, -Point2::X);
    outline.arc(left, r, -Point2::X, -Point2::Y);
    outline
}
