//! Twelve balls of radius 3, their centers evenly spaced on the circle of radius 10 about the z
//! axis in the plane z = 0, the first at (10, 0, 0). Neighboring balls, whose centers are 2·10·sin
//! 15° apart, overlap in a lens; no ball meets any other but its two neighbors. Join them, one
//! after another, into one ring.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let at = |k: usize| {
        let a = std::f64::consts::TAU * k as f64 / 12.0;
        [10.0 * libm::cos(a), 10.0 * libm::sin(a), 0.0]
    };
    let mut ring = ball(s, at(0), 3.0, ID)?;
    for k in 1..12 {
        let next = ball(s, at(k), 3.0, ID)?;
        ring = apply(Op::Union, &ring, &next)?;
    }
    Ok(ring)
}
