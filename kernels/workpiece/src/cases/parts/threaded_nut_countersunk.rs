//! A hex nut of the M6 coarse thread, on the z axis.
use crate::offsets::prism;
use crate::prelude::*;
use crate::sweeps::thread_ridge;

pub fn build(s: &mut Scene) -> Built {
    let (height, root3) = (5.2, 3f64.sqrt());
    let corners: Vec<[f64; 2]> = (0..6)
        .map(|k| {
            let at = from_angle(f64::from(k) * std::f64::consts::FRAC_PI_3) * (10.0 / root3);
            [at.x, at.y]
        })
        .collect();
    let mut nut = prism(&corners, 0.0, height)?;
    let bore = rod(s, 2, [0.0, 0.0], -1.0, height + 1.0, 3.0, 0.0)?;
    nut = apply(Op::Cut, &nut, &bore)?;
    // The ridge's section about the height 0: 7/8 wide at the wall, 1/4 at the crest.
    let minor = 3.0 - 5.0 * root3 / 16.0;
    let section = [
        [minor, -1.0 / 8.0],
        [3.0, -7.0 / 16.0],
        [3.0, 7.0 / 16.0],
        [minor, 1.0 / 8.0],
    ];
    let ridge = thread_ridge(s, "ridge", &section, 1.0, (0.0, height), 3.0)?;
    nut = apply(Op::Union, &nut, &ridge)?;
    // The countersinks: cones of half-angle 60°, 3.24 across at each face, run on past it.
    let deep = 3.24 / root3;
    let top = cone_along(s, [0.0, 0.0, height - deep], [0.0, 0.0, 1.0], 2.0 * deep, 6.48)?;
    nut = apply(Op::Cut, &nut, &top)?;
    let bottom = cone_along(s, [0.0, 0.0, deep], [0.0, 0.0, -1.0], 2.0 * deep, 6.48)?;
    apply(Op::Cut, &nut, &bottom)
}
