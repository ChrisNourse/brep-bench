//! A solid cone united with a ball. The cone's apex is at the origin and its base is a disk of
//! radius 5, 8 from the apex along its axis, which runs from the origin along (1, −0.3, 6): it
//! leans about 9.87° from +z, toward a bearing about 16.7° below +x. The ball has radius 2 and is
//! centered at (0, 0, −2), so that its top is at the origin, where the cone's apex stands on it.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let tip = cone_along(s, [0.0; 3], [1.0, -0.3, 6.0], 8.0, 5.0)?;
    let ball = ball(s, [0.0, 0.0, -2.0], 2.0, ID)?;
    apply(Op::Union, &tip, &ball)
}
