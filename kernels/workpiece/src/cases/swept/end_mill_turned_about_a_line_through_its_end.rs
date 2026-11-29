//! A block, the box from (−10, −10, −5) to (10, 10, 0), with a pocket cut into its top by an end
//! mill turned about a line that passes through its own flat end, as spot facing is done off
//! center.
use crate::sweeps::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    // No sweep of a solid. The mill is round about an upright line that
    // the turn's axis runs inside: every circle about the z axis lies in
    // it whole (out to 1.5) or meets it in one arc that the plane y = 0
    // halves. So what it passes through turning by 120° is the mill where
    // it starts and where it stops, and between them its section by the
    // half-plane y = 0, x ≥ 0, the rectangle 0 ≤ ρ ≤ 4.5,
    // −2 ≤ z ≤ 4, turned through the whole turn.
    let block = block(s, [-10.0, -10.0, -5.0], [10.0, 10.0, 0.0])?;
    let mill = rod(s, 2, [1.5, 0.0], -2.0, 4.0, 3.0, 0.0)?;
    let (start, pieces) = rectangle(0.0, -2.0, 4.5, 4.0);
    let mut swept = turned_through([0.0, 0.0], start, &pieces, 0.0, 120.0)?;
    for at in [0.0_f64, 120.0] {
        let turn = rotation_z(at.to_radians());
        swept = apply(Op::Union, &swept, &placed(&mill, &|p| turn * p)?)?;
    }
    apply(Op::Cut, &block, &swept)
}
