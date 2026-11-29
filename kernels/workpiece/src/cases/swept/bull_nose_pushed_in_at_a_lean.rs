//! A block, the box from (−8, −8, −8) to (8, 8, 0), with a hole bored into its top by a bull-nose
//! mill pushed straight down into it at a lean, stopping wholly inside it.
use crate::sweeps::*;
use crate::prelude::*;
use crate::scene::Piece;
use workpiece_shape::arcs::ellipse;

pub fn build(s: &mut Scene) -> Built {
    // No sweep of a solid. The mill is everything within 0.5 of the disc
    // D of radius 1.5 about c + 0.5a square to a (its end and its round),
    // and the cylinder of radius 2 from c + 0.5a to c + 3a. Slid along v,
    // the first passes through everything within 0.5 of what D does: the
    // sheet D's rim passes through (the side of D slid along v, the
    // kernel's sweep of it) thickened by 0.5 either way with the kernel's
    // thicken, and the first where it starts and where it stops (D grown
    // by 0.5, about D there). The cylinder is convex: every line along v that
    // meets it meets its section through its axis across v and its two
    // end discs, so it passes through itself where it starts and where it
    // stops and those slid along v (the one where it starts clear of the
    // block).
    let block = block(s, [-8.0; 3], [8.0, 8.0, 0.0])?;
    let (sin, cos) = 30.0_f64.to_radians().sin_cos();
    let a = Point3::new(sin, 0.0, cos);
    let c = Point3::new(0.0, 0.0, 4.0);
    let by = Point3::new(0.0, 0.0, -8.0);
    let side = a.cross(Point3::Y);
    let tau = std::f64::consts::TAU;
    let disc = ellipse(c + a * 0.5, side * 1.5, Point3::Y * 1.5, tau);
    let end = slid("end", &[disc], by)?;
    let base = c + a * 0.5;
    let flat = |p: Point3| (p - base).dot(a).abs() < 1e-7 || (p - base - by).dot(a).abs() < 1e-7;
    let capped = faces_at(&end, flat);
    let sheet: Vec<usize> = (0..end.faces.len())
        .filter(|f| !capped.contains(f))
        .collect();
    let mut all = kernel(thicken(&end, &sheet, 0.5, true, false))?;
    let grown = setup(s.outlined(
        base.to_array(),
        DQuat::from_rotation_arc(Point3::Y, a),
        [0.0, -0.5],
        &[
            (Piece::Line, [1.5, -0.5]),
            (
                Piece::Arc {
                    center: [1.5, 0.0],
                    clockwise: false,
                },
                [1.5, 0.5],
            ),
            (Piece::Line, [0.0, 0.5]),
            (Piece::Line, [0.0, -0.5]),
        ],
    ))?;
    all = apply(Op::Union, &all, &placed(&grown, &|p| p + by)?)?;
    // The cylinder, its section across v (along a and a × v), its ends.
    let across = a.cross(by).normalize();
    let (low, high) = (c + a * 0.5, c + a * 3.0);
    let section = polygon3(&[
        low - across * 2.0,
        high - across * 2.0,
        high + across * 2.0,
        low + across * 2.0,
    ])?;
    all = apply(Op::Union, &all, &slid("middle", &section, by)?)?;
    for at in [low, high] {
        let rim = ellipse(at, side * 2.0, Point3::Y * 2.0, tau);
        all = apply(Op::Union, &all, &slid("rim", &[rim], by)?)?;
    }
    let mill = setup(s.outlined(
        c.to_array(),
        DQuat::from_rotation_arc(Point3::Y, a),
        [0.0, 0.0],
        &[
            (Piece::Line, [1.5, 0.0]),
            (
                Piece::Arc {
                    center: [1.5, 0.5],
                    clockwise: false,
                },
                [2.0, 0.5],
            ),
            (Piece::Line, [2.0, 3.0]),
            (Piece::Line, [0.0, 3.0]),
            (Piece::Line, [0.0, 0.0]),
        ],
    ))?;
    all = apply(Op::Union, &all, &placed(&mill, &|p| p + by)?)?;
    apply(Op::Cut, &block, &all)
}
