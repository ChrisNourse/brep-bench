//! The solid of `swept/ball-screwed-round-a-tight-helix`, ten times larger: the solid a ball fills
//! as its center runs along a helix whose curvature is tighter than the ball, so that the tube
//! about the helix folds through itself.
use crate::prelude::*;
use workpiece_core::math::Point2;
use workpiece_shape::swept::{Outline, circle, helix, steady, swept};

pub fn build(s: &mut Scene) -> Built {
    // Everything within 20 of the helix's arc: everything within 2 of it (a tube round it, ended
    // by balls about its ends), grown by 18.
    let start = Point3::new(15.0, 0.0, 0.0);
    let path = done(helix(Point3::ZERO, Point3::Z, start, 30.0, 2.0, 0.0, false))?;
    let (sides, points) = circle(Point2::ZERO, 2.0);
    let at = steady(&points);
    let tube = done(swept(
        "tube",
        &Outline { sides, at: &at },
        &path,
        path.domain(),
        Point3::Z,
        100.0,
    ))?;
    let first = ball(s, start.into(), 2.0, ID)?;
    let last = ball(s, [15.0, 0.0, 60.0], 2.0, ID)?;
    let thin = apply(Op::Union, &apply(Op::Union, &tube, &first)?, &last)?;
    done(thickened(&thin, 18.0, None, false))
}
