//! A cylinder of radius 3 about the z axis, from its flat bottom at z = −10 up to where the plane z
//! = x·tan 30° cuts it: the plane crosses the axis at z = 0 and leans at 30° to the bottom, so the
//! top is the ellipse it cuts from the cylinder, with semi-axes 3 and 3/cos 30°.
use crate::offsets::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    grown(&slant_cut(s, 30.0)?, 1.0)
}
