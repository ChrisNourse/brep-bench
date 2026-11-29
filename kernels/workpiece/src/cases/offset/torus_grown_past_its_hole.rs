//! A solid torus about the z axis, centered on the origin, whose tube has radius 2 about a middle
//! circle of radius 4. Grow it by 3: the solid of every point within 3 of the torus.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let done = |made: anyhow::Result<Solid>| made.map_err(|why| Grade::Refused(format!("{why:#}")));
    let grown = |solid: &Solid, d: f64| done(thickened(solid, d, None, false));
    grown(&torus(s, 4.0, 2.0, 0.0)?, 3.0)
}
