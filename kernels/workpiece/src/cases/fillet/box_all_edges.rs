//! A cube of side 10 with all twelve of its edges rounded to radius 1. Three rounds meet at each
//! corner.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let cube = block(s, [0.0; 3], [10.0; 3])?;
    blended(&cube, &pick(&cube, |_, _, _| true), &round(1.0), true)
}
