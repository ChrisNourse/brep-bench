//! A curved block with a helical groove milled into it by a ball-end mill screwed across it.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_core::math::Point2;
use workpiece_shape::swept::{Outline, circle, helix, steady, swept};

pub fn build(s: &mut Scene) -> Built {
    // No sweep of a solid. The mill is the ball about (10, 0, 0) and the
    // cylinder above its middle. The ball sweeps the tube about its
    // center's helix with a ball at each end. The cylinder's section by
    // the plane y = 0, the rectangle 9 ≤ x ≤ 11, 0 ≤ z ≤ 3, carried
    // along the screw, is within what it sweeps; and the rest of what it
    // sweeps within the block is within the tube: a point the cylinder's
    // foot passes over before the section reaches it is within 1 of the
    // ball's center, level with it, when the foot is at its height, and
    // the cylinder's top is above the block all the way. Both ends are
    // clear of the block.
    let sector = ring_sector(8.0, 12.0, -2.0, 2.0, -30.0, 30.0)?;
    let (lead, from, to) = (3.0, -60.0, 60.0);
    let start = screw_of(from, lead * from / 360.0);
    let path = given(helix(
        Point3::ZERO,
        Point3::Z,
        start(Point3::new(10.0, 0.0, 0.0)),
        lead,
        (to - from) / 360.0,
        0.0,
        false,
    ))?;
    let (sides, points) = circle(Point2::ZERO, 1.0);
    let at = steady(&points);
    let mut all = kernel(swept(
        "tube",
        &Outline { sides, at: &at },
        &path,
        path.domain(),
        Point3::Z,
        30.0,
    ))?;
    let skew = rotation(Point3::new(1.0, 2.0, 3.0).normalize(), 1.0);
    let (a, b) = path.domain();
    for t in [a, b] {
        all = apply(
            Op::Union,
            &all,
            &ball(s, path.point_at(t).to_array(), 1.0, skew)?,
        )?;
    }
    let side = screwed(
        "side",
        &[
            Point3::new(9.0, 0.0, 0.0),
            Point3::new(11.0, 0.0, 0.0),
            Point3::new(11.0, 0.0, 3.0),
            Point3::new(9.0, 0.0, 3.0),
        ],
        lead,
        from,
        to,
    )?;
    all = apply(Op::Union, &all, &side)?;
    apply(Op::Cut, &sector, &all)
}
