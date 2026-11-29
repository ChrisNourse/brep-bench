//! A block from z = 0 to z = 10 whose plan, 80 along x and 40 along y with its corners rounded, has
//! a lobe hanging from its south side, and whose top rim is rounded to radius 2.
use crate::blends::*;
use crate::prelude::*;
use workpiece_core::math::Point2;

pub fn build(_: &mut Scene) -> Built {
    let p = Point2::new;
    let (n, e, s, w) = (p(0.0, 1.0), p(1.0, 0.0), p(0.0, -1.0), p(-1.0, 0.0));
    let mut plan = hand::Sided::default();
    plan.line(p(5.0, 0.0), p(30.0, 0.0));
    plan.arc(p(30.0, -5.0), 5.0, n, e);
    plan.arc(p(45.0, -5.0), 10.0, w, s);
    plan.arc(p(45.0, -5.0), 10.0, s, e);
    plan.line(p(55.0, -5.0), p(55.0, 0.0));
    plan.arc(p(60.0, 0.0), 5.0, w, n);
    plan.line(p(60.0, 5.0), p(75.0, 5.0));
    plan.arc(p(75.0, 10.0), 5.0, s, e);
    plan.line(p(80.0, 10.0), p(80.0, 35.0));
    plan.arc(p(75.0, 35.0), 5.0, e, n);
    plan.line(p(75.0, 40.0), p(5.0, 40.0));
    plan.arc(p(5.0, 35.0), 5.0, n, w);
    plan.line(p(0.0, 35.0), p(0.0, 5.0));
    plan.arc(p(5.0, 5.0), 5.0, w, s);
    let block = prism(plan, 0.0, 10.0, 200.0)?;
    let rim = level(&block, 10.0);
    blended(&block, &rim, &round(2.0), true)
}
