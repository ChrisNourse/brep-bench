//! The box from the origin to (10, 8, 6), shrunk by 1: the solid of every point at least 1 from the
//! box's outside.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    let grown = |solid: &Solid, d: f64| done(thickened(solid, d, None, false));
    let box_ = |s: &mut Scene| block(s, [0.0; 3], [10.0, 8.0, 6.0]);
    grown(&box_(s)?, -1.0)
}
