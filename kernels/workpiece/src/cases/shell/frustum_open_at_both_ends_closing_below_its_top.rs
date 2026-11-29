//! A solid cone frustum on the z axis, its base the disk of radius 6 at z = 0 and its top the disk of
//! radius 3 at z = 4, so its side is 5 long and leans in at the half-angle α with sin α = 3/5; the
//! side, run on, would close at its apex (0, 0, 8). Shell it inward to a wall 2.7 thick, open at both its
//! base, z = 0, and its top, z = 4.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let cone = frustum(s, (6.0, 0.0), (3.0, 4.0), 0.0)?;
    shelled(&cone, 2.7, &|p| near(p.z, 0.0) || near(p.z, 4.0), false)
}
