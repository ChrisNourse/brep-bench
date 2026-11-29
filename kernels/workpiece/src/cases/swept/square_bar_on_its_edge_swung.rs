//! The solid a square bar fills as it is swung a quarter turn about an axis it faces with an edge.
use crate::sweeps::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    // No sweep of a solid. Every circle about the z axis that meets the
    // bar meets it in one arc that the plane y = 0 halves (the bar is
    // symmetric in it, and narrows away from it either way), so what it
    // passes through turning by 90° is the bar where it starts and where
    // it stops, and between them its section by that plane, the
    // rectangle 4 ≤ ρ ≤ 8, 0 ≤ z ≤ 3, turned through the whole turn.
    let side = 2.0 * 2.0_f64.sqrt();
    let bar = setup(s.cube(
        [6.0, 0.0, 1.5],
        [side, side, 3.0],
        rotation_z(std::f64::consts::FRAC_PI_4),
    ))?;
    let (start, pieces) = rectangle(4.0, 0.0, 8.0, 3.0);
    let mut swept = turned_through([0.0, 0.0], start, &pieces, 0.0, 90.0)?;
    for at in [0.0_f64, 90.0] {
        let turn = rotation_z(at.to_radians());
        swept = apply(Op::Union, &swept, &placed(&bar, &|p| turn * p)?)?;
    }
    Ok(swept)
}
