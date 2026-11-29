//! A plate, the cylinder of radius 8 on the z axis from z = −4 to z = 0, with a post standing on
//! it, the cylinder of radius 3 from z = 0 to z = 8. The concave edge where the post meets the
//! plate, the circle of radius 3 at z = 0, is filleted to radius 2: a quarter of a torus whose tube
//! has radius 2 about the circle of radius 5 at z = 2, concave, tangent to the post's side at z = 2
//! and to the plate's top at radius 5. Grow the solid by 3: every point within 3 of it.
use crate::offsets::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let plate = rod(s, 2, [0.0, 0.0], -4.0, 0.0, 8.0, 0.0)?;
    let post = rod(s, 2, [0.0, 0.0], 0.0, 8.0, 3.0, 0.0)?;
    let joined = apply(Op::Union, &plate, &post)?;
    let filleted = blended(&joined, &rim(&joined, 3.0, 0.0), &round(2.0), false)?;
    grown(&filleted, 3.0)
}
