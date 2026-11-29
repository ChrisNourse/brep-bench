//! A T-shaped block: the outline through (0, 0), (20, 0), (20, 4), (13, 4), (13, 16), (7, 16), (7,
//! 4) and (0, 4) in the plane z = 0, extruded from z = 0 to z = 8. Its bar is 20 by 4 and its stem,
//! 6 wide, stands 12 past the bar.
use crate::offsets::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let tee = blocks(
        s,
        &[
            ([0.0, 0.0, 0.0], [20.0, 4.0, 8.0]),
            ([7.0, 4.0, 0.0], [13.0, 16.0, 8.0]),
        ],
    )?;
    sides_drafted(&tee, 45.0)
}
