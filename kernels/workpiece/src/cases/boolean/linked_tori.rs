//! Two solid tori, each with middle-circle radius 3 and tube radius 0.5:
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let first = torus(s, 3.0, 0.5, 0.0)?;
    // About the line through (3, 0, 0) along y.
    let second = setup(s.turned([3.0, 0.0, 0.0], ID, &[], Some(([3.0, 0.0], 0.5)), None))?;
    apply(Op::Union, &first, &second)
}
