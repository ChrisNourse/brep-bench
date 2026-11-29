//! A block 40 by 40 by 8, from (−20, −20, 0) to (20, 20, 8), with an L-shaped pocket cut down into
//! its top. The pocket's outline is the polygon through (−12, −12), (12, −12), (12, 0), (0, 0), (0,
//! 12) and (−12, 12), three squares of side 12, with its corners rounded: the five convex corners
//! to radius 1, and the re-entrant corner at the origin to radius 3, an arc about (3, 3). It is cut
//! 5 deep, so that its floor is the plane z = 3. Its walls are six planes, five quarter cylinders
//! of radius 1 with the cavity inside them, and one quarter cylinder of radius 3 about the upright
//! line x = y = 3 that stands out into the cavity, the block's material inside it.
use crate::blends::*;
use crate::prelude::*;
use workpiece_core::math::Point2;

pub fn build(s: &mut Scene) -> Built {
    let p = Point2::new;
    let (n, e, so, w) = (p(0.0, 1.0), p(1.0, 0.0), p(0.0, -1.0), p(-1.0, 0.0));
    let mut l = hand::Sided::default();
    l.line(p(-11.0, -12.0), p(11.0, -12.0));
    l.arc(p(11.0, -11.0), 1.0, so, e);
    l.line(p(12.0, -11.0), p(12.0, -1.0));
    l.arc(p(11.0, -1.0), 1.0, e, n);
    l.line(p(11.0, 0.0), p(3.0, 0.0));
    l.arc(p(3.0, 3.0), 3.0, so, w);
    l.line(p(0.0, 3.0), p(0.0, 11.0));
    l.arc(p(-1.0, 11.0), 1.0, e, n);
    l.line(p(-1.0, 12.0), p(-11.0, 12.0));
    l.arc(p(-11.0, 11.0), 1.0, n, w);
    l.line(p(-12.0, 11.0), p(-12.0, -11.0));
    l.arc(p(-11.0, -11.0), 1.0, w, so);
    let whole = block(s, [-20.0, -20.0, 0.0], [20.0, 20.0, 8.0])?;
    let pocket = prism(l, 3.0, 9.0, 60.0)?;
    let pocketed = apply(Op::Cut, &whole, &pocket)?;
    let floor = level(&pocketed, 3.0);
    blended(&pocketed, &floor, &round(1.0), true)
}
