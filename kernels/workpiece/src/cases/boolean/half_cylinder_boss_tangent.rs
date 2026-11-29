//! Take a cube of side 10 between the origin and (10, 10, 10). Unite it with a cylinder of radius 5
//! and height 10 that stands on the xy plane, its axis at x = 10, y = 5. Half of the cylinder lies
//! inside the cube. Its surface touches the cube's faces y = 0 and y = 10 exactly along the cube's
//! edges at x = 10.
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let a = block(s, [0.0; 3], [10.0; 3])?;
    let b = rod(s, 2, [10.0, 5.0], 0.0, 10.0, 5.0, 0.0)?;
    apply(Op::Union, &a, &b)
}
