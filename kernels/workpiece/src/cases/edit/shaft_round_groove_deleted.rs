//! A shaft, the cylinder of radius 5 about the z axis from z = 0 to z = 20, with a round-bottomed
//! groove turned into it: the torus about the z axis whose tube, of radius 1.5, runs round the circle
//! of radius 5 at z = 10 is cut away. The groove is one face, the inner half of that torus, from z =
//! 8.5 to z = 11.5, down to radius 3.5 at z = 10.
use crate::edits::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let shaft = rod(s, 2, [0.0, 0.0], 0.0, 20.0, 5.0, 0.0)?;
    let tube = setup(s.turned(
        [0.0, 0.0, 10.0],
        upright(),
        &[],
        Some(([5.0, 0.0], 1.5)),
        None,
    ))?;
    let grooved = apply(Op::Cut, &shaft, &tube)?;
    let groove = faces_at(&grooved, |p| on_tube(p, 5.0, 10.0, 1.5));
    deleted(&grooved, &groove)
}
