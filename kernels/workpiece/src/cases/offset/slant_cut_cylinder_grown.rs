//! A cylinder of radius 3 about the z axis, from its flat bottom at z = −10 up to where the plane z
//! = x·tan 45° cuts it: the plane crosses the axis at z = 0 and leans at 45° to the bottom, so the
//! top is the ellipse it cuts from the cylinder, with semi-axes 3 and 3/cos 45°.
use crate::offsets::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    grown(&slant_cut(s, 45.0)?, 1.0)
}
