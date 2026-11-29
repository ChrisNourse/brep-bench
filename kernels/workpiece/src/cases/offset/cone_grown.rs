//! A cone on the z axis with a base of radius 3 at z = 0 and its apex at (0, 0, 4), grown by 1: the
//! solid of every point within 1 of the cone.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    let grown = |solid: &Solid, d: f64| done(thickened(solid, d, None, false));
    grown(&cone(s, 4.0, 0.0, 3.0)?, 1.0)
}
