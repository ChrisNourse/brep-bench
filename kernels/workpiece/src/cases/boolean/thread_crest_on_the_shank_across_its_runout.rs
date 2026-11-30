//! A shank on the z axis and its external thread of the M8 coarse pitch, 1.25, right-handed, of the
//! metric basic profile, united.
use crate::edits::turned_z;
use crate::prelude::*;
use crate::sweeps::thread_ridge;

pub fn build(s: &mut Scene) -> Built {
    let pitch = 1.25;
    let minor = 4.0 - 5.0 * 3f64.sqrt() * pitch / 16.0;
    let shank = turned_z(
        s,
        &[
            [0.0, 0.0],
            [4.0, 0.0],
            [4.0, 7.5],
            [minor, 10.625],
            [minor, 18.125],
            [0.0, 18.125],
        ],
        0.0,
    )?;
    // The ridge's section about the height 0: 3/4 of the pitch wide at the minor radius, 1/8 at
    // the crest.
    let section = [
        [minor, -3.0 * pitch / 8.0],
        [4.0, -pitch / 16.0],
        [4.0, pitch / 16.0],
        [minor, 3.0 * pitch / 8.0],
    ];
    let ridge = thread_ridge(s, "ridge", &section, pitch, (6.25, 15.625), 5.0)?;
    apply(Op::Union, &shank, &ridge)
}
