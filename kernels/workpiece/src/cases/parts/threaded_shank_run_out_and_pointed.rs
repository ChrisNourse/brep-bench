//! The shank of an M6 screw 16 long, on the z axis from z = 0 (where its head would be) to its
//! point at z = 16, with an external thread of pitch 1, right-handed, of the metric basic profile.
use crate::edits::turned_z;
use crate::prelude::*;
use crate::sweeps::thread_ridge;

pub fn build(s: &mut Scene) -> Built {
    let minor = 3.0 - 5.0 * 3f64.sqrt() / 16.0;
    let shank = turned_z(
        s,
        &[
            [0.0, 0.0],
            [3.0, 0.0],
            [3.0, 0.5],
            [minor, 3.0],
            [minor, 15.8],
            [minor - 0.2, 16.0],
            [0.0, 16.0],
        ],
        0.0,
    )?;
    // The ridge's section about the height 1/2: 3/4 wide at the core, 1/8 at the crest.
    let section = [
        [minor, 0.5 - 3.0 / 8.0],
        [3.0, 0.5 - 1.0 / 16.0],
        [3.0, 0.5 + 1.0 / 16.0],
        [minor, 0.5 + 3.0 / 8.0],
    ];
    let ridge = thread_ridge(s, "ridge", &section, 1.0, (0.5, 16.0), 4.0)?;
    // The point's cone, at 45° through (r₁ − 0.2, 16), and everything inside it kept.
    let apex = 16.0 + minor - 0.2;
    let point = cone_along(s, [0.0, 0.0, apex], [0.0, 0.0, -1.0], apex, apex)?;
    let ridge = apply(Op::Intersect, &ridge, &point)?;
    apply(Op::Union, &shank, &ridge)
}
