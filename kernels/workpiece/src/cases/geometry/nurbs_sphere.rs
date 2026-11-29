//! A ball of radius 5 centered on the origin, its whole surface one rational B-spline surface (a
//! NURBS), the standard biquadratic sphere: a 9 × 5 net whose first and last rows each collapse to
//! a single point, a pole.
use crate::prelude::*;

pub fn build(_: &mut Scene) -> Built {
    handmade(hand::ball(5.0))
}
