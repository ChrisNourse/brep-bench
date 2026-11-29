//! The bored frustum of `shell/bored-frustum-sealed-below-its-opening` with every length 3.1 times
//! as long. A solid cone frustum on the z axis, its base the disk of radius 18.6 at z = 0 and its top
//! the disk of radius 9.3 at z = 12.4, so its side is 15.5 long and leans in at the half-angle α with
//! sin α = 3/5, bored through along the axis by a hole of radius 3.1. Its top is the annulus between
//! radii 3.1 and 9.3 at z = 12.4. Shell it inward to a wall 3.1 thick, open at its top.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let k = 3.1;
    let cone = frustum(s, (6.0 * k, 0.0), (3.0 * k, 4.0 * k), 0.0)?;
    let bore = rod(s, 2, [0.0, 0.0], -k, 5.0 * k, k, 0.0)?;
    let bored = apply(Op::Cut, &cone, &bore)?;
    shelled(&bored, k, &|p| near(p.z, 4.0 * k), false)
}
