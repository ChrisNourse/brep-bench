//! A four-armed star handle, as on a radiator valve: a flat star outline in the xz plane, extruded
//! 12 along y with a draft.
use crate::prelude::*;
use workpiece_core::math::Point2;

pub fn build(_: &mut Scene) -> Built {
    let (tip, fillet) = (4.0, 3.0);
    let (reach, waist) = (33.1, 15.9);
    let (height, lean) = (12.0, libm::tan(2f64.to_radians()));
    // Across a side of the first arm, from its tip's circle to
    // the fillet's: the line touches both, between them.
    let first = Point2::new(reach, 0.0);
    let beside = from_angle(std::f64::consts::FRAC_PI_4) * waist;
    let apart = first.distance(beside);
    let across =
        from_angle(-libm::acos((tip + fillet) / apart)).rotate((beside - first) / apart);
    let mirrored = Point2::new(across.y, across.x);
    let mut sides = hand::Sided::default();
    // The outline moved `d` inward: the tips' circles that much
    // smaller and the fillets' that much larger, about the same
    // centers, and the lines between touching them as before.
    let outline = |d: f64| {
        let mut all = hand::Sided::default();
        for k in 0..4 {
            let turn = from_angle(f64::from(k) * std::f64::consts::FRAC_PI_2);
            let (n, m) = (turn.rotate(across), turn.rotate(mirrored));
            let (center, corner) = (turn.rotate(first), turn.rotate(beside));
            let next = turn.rotate(first).perp();
            let before = turn.rotate(Point2::new(across.x, -across.y));
            all.arc(center, tip - d, before, turn);
            all.arc(center, tip - d, turn, n);
            all.line(center + n * (tip - d), corner - n * (fillet + d));
            all.arc(corner, fillet + d, -n, -m);
            all.line(corner - m * (fillet + d), next + m * (tip - d));
        }
        all
    };
    sides.sides = outline(0.0).sides;
    carried(
        &sides.sides,
        &|f| outline(height * lean * f).points,
        Point3::ZERO,
        Point3::new(0.0, height, 0.0),
        Point3::Z,
        100.0,
    )
}
