//! An L-shaped block: the outline through (0, 0), (20, 0), (20, 5), (5, 5), (5, 15) and (0, 15) in
//! the plane z = 0, extruded from z = 0 to z = 8. Both of its arms are 5 wide.
use crate::offsets::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    sides_drafted(&l_plate(s)?, 30.0)
}
