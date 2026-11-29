//! A puck: the cylinder of radius 6 on the z axis from z = 0 to z = 10 with both its circular edges
//! rounded to radius 2, each round a quarter of a torus whose tube has radius 2 about the circle of
//! radius 4 at z = 2 or z = 8. Shrink it by 2: the solid of every point at least 2 from the puck's
//! outside.
use crate::offsets::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let puck = rod(s, 2, [0.0, 0.0], 0.0, 10.0, 6.0, 0.0)?;
    let mut rims = rim(&puck, 6.0, 0.0);
    rims.extend(rim(&puck, 6.0, 10.0));
    let rounded = blended(&puck, &rims, &round(2.0), false)?;
    grown(&rounded, -2.0)
}
