//! A bottle cap on the z axis, its panel on top, open below.
use crate::edits::turned_z;
use crate::prelude::*;
use crate::sweeps::{polygon3, slid, thread_ridge};

pub fn build(s: &mut Scene) -> Built {
    // The shell: the panel and the skirt under it, its corners sharp.
    let mut cap = turned_z(
        s,
        &[
            [0.0, 10.4],
            [13.85, 10.4],
            [13.85, 0.0],
            [14.75, 0.0],
            [14.75, 11.6],
            [0.0, 11.6],
        ],
        0.0,
    )?;
    // The knurl: each tooth's level outline at z = 1, slid up to z = 10.2.
    let pitch = 4f64.to_radians();
    let at = |r: f64, turns: f64| {
        let w = from_angle(turns * pitch) * r;
        Point3::new(w.x, w.y, 1.0)
    };
    for n in 0..90 {
        let n = f64::from(n);
        let tooth = polygon3(&[
            at(14.75, n + 0.5),
            at(15.05, n + 0.625),
            at(15.05, n + 0.875),
            at(14.75, n + 1.0),
        ])?;
        let tooth = slid(&format!("tooth{n}"), &tooth, Point3::Z * 9.2)?;
        cap = apply(Op::Union, &cap, &tooth)?;
    }
    // The thread: 0.675 wide at its crest, at 12.8, and wider by 2/√3 for each step out to the
    // wall, about the height 2.
    let half = |r: f64| (0.675 + (r - 12.8) * 2.0 / 3f64.sqrt()) / 2.0;
    let section = [
        [12.8, 2.0 - half(12.8)],
        [13.85, 2.0 - half(13.85)],
        [13.85, 2.0 + half(13.85)],
        [12.8, 2.0 + half(12.8)],
    ];
    let ridge = thread_ridge(s, "ridge", &section, 2.7, (2.0, 8.8), 13.85)?;
    apply(Op::Union, &cap, &ridge)
}
