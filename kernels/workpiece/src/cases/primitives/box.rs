//! A rectangular block 10 long in x, 20 in y and 30 in z, with one corner at the origin and the
//! opposite corner at (10, 20, 30).
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    block(s, [0.0; 3], [10.0, 20.0, 30.0])
}
