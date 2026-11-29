//! A block, the cylinder of radius 10 on the z axis from z = 0 to z = 8, with a blind bore in its
//! top: the cylinder of radius 5 from z = 2 up through the top is cut away, leaving a flat floor at
//! z = 2. The concave edge where the bore's side meets its floor, the circle of radius 5 at z = 2,
//! is filleted to radius 2: a quarter of a torus whose tube has radius 2 about the circle of radius
//! 3 at z = 4, concave, tangent to the floor at radius 3 and to the bore's side at z = 4. Grow the
//! solid by 3: every point within 3 of it.
use crate::offsets::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let whole = rod(s, 2, [0.0, 0.0], 0.0, 8.0, 10.0, 0.0)?;
    let bore = rod(s, 2, [0.0, 0.0], 2.0, 9.0, 5.0, 0.0)?;
    let bored = apply(Op::Cut, &whole, &bore)?;
    let filleted = blended(&bored, &rim(&bored, 5.0, 2.0), &round(2.0), false)?;
    grown(&filleted, 3.0)
}
