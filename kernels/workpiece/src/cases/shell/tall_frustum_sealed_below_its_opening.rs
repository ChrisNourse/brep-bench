//! A solid cone frustum on the z axis, its base the disk of radius 7 at z = 0 and its top the disk of
//! radius 1 at z = 8, so its side is 10 long and leans in at the half-angle α with sin α = 3/5; the
//! side, run on, would close at its apex (0, 0, 28/3). Shell it inward to a wall 2 thick, open at its
//! top face, z = 8.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let cone = frustum(s, (7.0, 0.0), (1.0, 8.0), 0.0)?;
    shelled(&cone, 2.0, &|p| near(p.z, 8.0), false)
}
