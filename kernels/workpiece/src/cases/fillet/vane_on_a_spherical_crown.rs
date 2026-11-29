//! A disc with a crowned top and a thin vane standing on it, the loop where the vane meets the
//! crown rounded.
use crate::blends::*;
use crate::prelude::*;
use crate::scene::Piece;
use workpiece_core::math::Point2;

pub fn build(s: &mut Scene) -> Built {
    let centre = 3.0 - 100.0 * 63f64.sqrt();
    let crown = Piece::Arc {
        center: [0.0, centre],
        clockwise: false,
    };
    let disc = setup(s.outlined(
        [0.0; 3],
        upright(),
        [0.0, 0.0],
        &[
            (Piece::Line, [100.0, 0.0]),
            (Piece::Line, [100.0, 3.0]),
            (crown, [0.0, centre + 800.0]),
            (Piece::Line, [0.0, 0.0]),
        ],
    ))?;
    let p = Point2::new;
    let (n, e, so, w) = (p(0.0, 1.0), p(1.0, 0.0), p(0.0, -1.0), p(-1.0, 0.0));
    let mut plan = hand::Sided::default();
    plan.line(p(22.0, -2.0), p(88.0, -2.0));
    plan.arc(p(88.0, 0.0), 2.0, so, e);
    plan.arc(p(88.0, 0.0), 2.0, e, n);
    plan.line(p(88.0, 2.0), p(22.0, 2.0));
    plan.arc(p(22.0, 0.0), 2.0, n, w);
    plan.arc(p(22.0, 0.0), 2.0, w, so);
    let vane = prism(plan, 1.0, 31.0, 200.0)?;
    let both = apply(Op::Union, &disc, &vane)?;
    let sphere = Point3::new(0.0, 0.0, centre);
    let foot = pick(&both, |a, m, b| {
        [a, m, b].iter().all(|p| near(p.distance(sphere), 800.0))
            && m.x > 19.0
            && m.x < 91.0
            && m.y.abs() < 2.1
    });
    blended(&both, &foot, &round(2.0), true)
}
