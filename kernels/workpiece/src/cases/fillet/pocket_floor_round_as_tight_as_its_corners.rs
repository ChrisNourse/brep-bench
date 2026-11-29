//! A block 80 by 60 by 16, from (−40, −30, 0) to (40, 30, 16), with a pocket cut down into its top:
//! the rectangle from (−25, −15) to (25, 15) with its four corners rounded to radius 4, cut 10
//! deep, so that its floor is the plane z = 6 and its walls are four planes and four quarter
//! cylinders of radius 4, about the upright lines x = ±21, y = ±11.
use crate::blends::*;
use crate::prelude::*;
use workpiece_core::math::Point2;

pub fn build(s: &mut Scene) -> Built {
    let p = Point2::new;
    let (n, e, so, w) = (p(0.0, 1.0), p(1.0, 0.0), p(0.0, -1.0), p(-1.0, 0.0));
    let mut outline = hand::Sided::default();
    outline.line(p(-21.0, -15.0), p(21.0, -15.0));
    outline.arc(p(21.0, -11.0), 4.0, so, e);
    outline.line(p(25.0, -11.0), p(25.0, 11.0));
    outline.arc(p(21.0, 11.0), 4.0, e, n);
    outline.line(p(21.0, 15.0), p(-21.0, 15.0));
    outline.arc(p(-21.0, 11.0), 4.0, n, w);
    outline.line(p(-25.0, 11.0), p(-25.0, -11.0));
    outline.arc(p(-21.0, -11.0), 4.0, w, so);
    let whole = block(s, [-40.0, -30.0, 0.0], [40.0, 30.0, 16.0])?;
    let pocket = prism(outline, 6.0, 17.0, 100.0)?;
    let pocketed = apply(Op::Cut, &whole, &pocket)?;
    let floor = level(&pocketed, 6.0);
    blended(&pocketed, &floor, &round(4.0), true)
}
