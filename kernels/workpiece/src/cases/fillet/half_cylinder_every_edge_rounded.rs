//! The half of the cylinder of radius 5 about the z axis from z = 0 to z = 10 where y ≥ 0: a
//! half-round bar with a flat face on the plane y = 0. Round every one of its edges to radius 1:
//! the two half-circle rims where the round face meets the ends, the two straight edges where it
//! meets the flat face, and the four straight edges where the flat face meets the ends. Three
//! rounds meet at each of the four corners, closed by the ball of radius 1 that touches all three
//! faces there.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let far = 100.0;
    // (Its seam turned to the half that is cut away.)
    let bar = rod(s, 2, [0.0, 0.0], 0.0, 10.0, 5.0, -FRAC_PI_2)?;
    let below = block(s, [-far, -far, -far], [far, 0.0, far])?;
    let half = apply(Op::Cut, &bar, &below)?;
    blended(&half, &pick(&half, |_, _, _| true), &round(1.0), true)
}
