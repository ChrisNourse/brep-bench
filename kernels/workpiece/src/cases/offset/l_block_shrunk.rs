//! The L-shaped plate whose outline in the xy plane is the polygon through (0, 0), (20, 0), (20,
//! 5), (5, 5), (5, 15) and (0, 15), extruded 8 along +z. Shrink it by 1: the solid of every point
//! at least 1 from the plate's outside.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    let grown = |solid: &Solid, d: f64| done(thickened(solid, d, None, false));
    grown(&l_plate(s)?, -1.0)
}
