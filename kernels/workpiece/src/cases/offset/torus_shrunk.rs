//! A solid torus about the z axis, centered on the origin, whose tube has radius 3 about a middle
//! circle of radius 10. Shrink it by 1.5: the solid of every point at least 1.5 from the torus's
//! outside.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    let grown = |solid: &Solid, d: f64| done(thickened(solid, d, None, false));
    grown(&torus(s, 10.0, 3.0, 0.0)?, -1.5)
}
