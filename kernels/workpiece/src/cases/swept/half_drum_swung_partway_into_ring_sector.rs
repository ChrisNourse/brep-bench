//! A curved block with a notch cut into it by half a drum swung partway into it, flat face first.
use crate::sweeps::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    // No sweep of a solid. Every circle about the z axis that meets the
    // half drum meets it in one arc ending on its flat face, in the plane
    // y = 0: what it passes through turning from −140° to 30° is the half
    // drum where it starts and where it stops, and between them its flat
    // face, the rectangle 9 ≤ ρ ≤ 11, |z| ≤ 0.5, turned through the whole
    // turn.
    let sector = ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?;
    let drum = rod(s, 2, [10.0, 0.0], -0.5, 0.5, 1.0, 0.0)?;
    let half = apply(
        Op::Cut,
        &drum,
        &block(s, [8.0, 0.0, -1.0], [12.0, 2.0, 1.0])?,
    )?;
    let (start, pieces) = rectangle(9.0, -0.5, 11.0, 0.5);
    let mut swept = turned_through([0.0, 0.0], start, &pieces, -140.0, 170.0)?;
    for at in [-140.0_f64, 30.0] {
        let turn = rotation_z(at.to_radians());
        swept = apply(Op::Union, &swept, &placed(&half, &|p| turn * p)?)?;
    }
    apply(Op::Cut, &sector, &swept)
}
